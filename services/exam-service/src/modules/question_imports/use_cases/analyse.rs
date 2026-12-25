use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, Refusal};
use uuid::Uuid;

use crate::modules::exam_packages::{
    ExamPackageDetail, ExamPackageStatus, assert_can_change, assert_editable, find_package_detail,
};
use crate::modules::question_imports::docx_reader::ExtractedImage;
use crate::modules::question_imports::domain::validate::{duplicate_rows, validate_identity};
use crate::modules::question_imports::domain::{
    IMPORT_MAX_QUESTIONS, ImportRowIssue, ParsedQuestion, SheetIdentity,
};
use crate::modules::question_imports::use_cases::ImportInput;
use crate::modules::question_imports::use_cases::parse::{parse_file, validate_upload_header};
use crate::modules::questions::{
    QuestionContent, QuestionPin, QuestionType, assert_valid_points, find_pinned_versions,
    prepare_question, resolve_author,
};
use crate::shared::teacher_scope::{TeacherScope, TeacherScopeResult};
use crate::state::ExamState;

pub(super) struct PreparedRow {
    pub(super) question_type: QuestionType,
    pub(super) body_html: String,
    pub(super) content: QuestionContent,
    pub(super) points: f64,
}

pub(super) struct ImportAnalysis {
    pub(super) pkg: ExamPackageDetail,
    pub(super) next: ExamPackageStatus,
    pub(super) author_employee_id: Option<Uuid>,
    pub(super) identity: SheetIdentity,
    pub(super) warnings: Vec<Refusal>,
    pub(super) rows: usize,
    pub(super) good: Vec<PreparedRow>,
    pub(super) errors: Vec<ImportRowIssue>,
    pub(super) duplicates: Vec<usize>,
    pub(super) images: Vec<ExtractedImage>,
}

async fn load_editable_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
) -> Result<(ExamPackageDetail, ExamPackageStatus, bool, Uuid), AppError> {
    let pkg = find_package_detail(&state.pool, package_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_PACKAGE_NOT_FOUND"))?;
    let scope = TeacherScope::for_user(&*state.employee, &*state.academic, user).await?;
    scope.assert_covers(pkg.package.subject_id, pkg.package.grade_id)?;
    let manage_all = scope == TeacherScopeResult::All;
    let user_id = user.user_uuid()?;
    assert_can_change(pkg.package.created_by_id, user_id, manage_all)?;
    let next = assert_editable(pkg.package.status)?;
    Ok((pkg, next, manage_all, user_id))
}

async fn resolve_nik_author(
    state: &ExamState,
    user: &AuthenticatedUser,
    user_id: Uuid,
    manage_all: bool,
    nik_raw: &str,
    errors: &mut Vec<ImportRowIssue>,
) -> Result<Option<Uuid>, AppError> {
    let nik = nik_raw.trim();
    if nik.is_empty() {
        return Ok(None);
    }
    let nik_user_id = state.identity_directory.find_user_id_by_nik(nik).await?;
    let nik_emp_id = match nik_user_id {
        Some(uid) => state.employee.find_employee_id_by_user_id(uid).await?,
        None => None,
    };
    let Some(emp_id) = nik_emp_id else {
        errors.push(ImportRowIssue {
            row: 0,
            refusal: Refusal::new("TEACHER_NIK_NOT_FOUND"),
        });
        return Ok(None);
    };
    if !manage_all {
        let own = state.employee.find_employee_id_by_user_id(user_id).await?;
        if own != Some(emp_id) {
            return Err(AppError::forbidden("NIK_IN_FILE_NOT_YOURS"));
        }
    }
    let resolved = resolve_author(&*state.employee, user, manage_all, Some(emp_id)).await?;
    Ok(Some(resolved))
}

fn prepare_rows(
    questions: &[ParsedQuestion],
    errors: &mut Vec<ImportRowIssue>,
) -> Result<(Vec<PreparedRow>, Vec<ParsedQuestion>), AppError> {
    let mut good = Vec::new();
    let mut good_parsed = Vec::new();
    for q in questions {
        let check = assert_valid_points(q.points)
            .and_then(|()| prepare_question(q.question_type, &q.body_html, &q.content));
        match check {
            Ok(prepared) => {
                good.push(PreparedRow {
                    question_type: q.question_type,
                    body_html: prepared.body_html,
                    content: prepared.content,
                    points: q.points,
                });
                good_parsed.push(q.clone());
            }
            Err(err) if err.status_code().is_client_error() => {
                errors.push(ImportRowIssue {
                    row: q.row,
                    refusal: err.into_refusal(),
                });
            }
            Err(err) => return Err(err),
        }
    }
    Ok((good, good_parsed))
}

async fn find_duplicates(
    state: &ExamState,
    pkg: &ExamPackageDetail,
    good_parsed: &[ParsedQuestion],
) -> Result<Vec<usize>, AppError> {
    let pins: Vec<QuestionPin> = pkg
        .items
        .iter()
        .map(|i| QuestionPin {
            question_id: i.question_id,
            number: i.question_version,
        })
        .collect();
    let existing: Vec<String> = find_pinned_versions(&state.pool, &pins)
        .await?
        .into_iter()
        .map(|q| q.body_html)
        .collect();
    Ok(duplicate_rows(&existing, good_parsed))
}

pub(super) async fn analyse_import(
    state: &ExamState,
    user: &AuthenticatedUser,
    input: ImportInput,
    validate_images: bool,
) -> Result<ImportAnalysis, AppError> {
    let is_excel = validate_upload_header(&input)?;
    let (pkg, next, manage_all, user_id) =
        load_editable_package(state, user, input.package_id).await?;
    let (sheet, images) = parse_file(state, input.bytes, is_excel, validate_images).await?;
    let rows = sheet.questions.len() + sheet.errors.len();
    if rows > IMPORT_MAX_QUESTIONS {
        return Err(AppError::bad_request("TOO_MANY_QUESTIONS_IN_FILE").with("max", 500));
    }
    let mut errors = sheet.errors;
    let subject_ids = [pkg.package.subject_id];
    let grade_ids = [pkg.package.grade_id];
    let (subjects, grades) = tokio::try_join!(
        state.academic.subjects_by_ids(&subject_ids),
        state.academic.grades_by_ids(&grade_ids)
    )?;
    let (Some(subject), Some(grade)) = (subjects.first(), grades.first()) else {
        return Err(AppError::bad_request("PACKAGE_SUBJECT_OR_GRADE_NOT_FOUND"));
    };
    for refusal in validate_identity(&sheet.identity, &subject.name, grade.level) {
        errors.push(ImportRowIssue { row: 0, refusal });
    }
    let author_employee_id = resolve_nik_author(
        state,
        user,
        user_id,
        manage_all,
        &sheet.identity.nik,
        &mut errors,
    )
    .await?;
    let (good, good_parsed) = prepare_rows(&sheet.questions, &mut errors)?;
    let duplicates = find_duplicates(state, &pkg, &good_parsed).await?;
    errors.sort_by_key(|e| e.row);
    Ok(ImportAnalysis {
        pkg,
        next,
        author_employee_id,
        identity: sheet.identity,
        warnings: sheet.warnings,
        rows,
        good,
        errors,
        duplicates,
        images,
    })
}
