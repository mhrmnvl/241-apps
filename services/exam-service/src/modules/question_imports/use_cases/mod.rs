mod analyse;
mod images;
mod parse;

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::{PACKAGE_CHANGED_MESSAGE, PackageEdit, add_questions_atomic};
use crate::modules::question_imports::domain::{
    ImportRowIssue, SheetIdentity, TypeCounts, TypePoints, count_warnings,
};
use crate::modules::question_imports::templates::{
    ImportTemplate, TemplateFormat, TemplateLayout, build_template,
};
use crate::modules::question_imports::use_cases::analyse::{ImportAnalysis, analyse_import};
use crate::modules::question_imports::use_cases::images::upload_and_substitute_images;
use crate::modules::questions::NewQuestionInput;
use crate::state::ExamState;

pub struct ImportInput {
    pub bytes: Vec<u8>,
    pub file_name: String,
    pub package_id: Uuid,
    pub confirm_duplicates: bool,
}

pub struct ImportPreview {
    pub identity: SheetIdentity,
    pub author_name: Option<String>,
    pub counts: TypeCounts,
    pub points: TypePoints,
    pub total_points: f64,
    pub total: usize,
    pub errors: Vec<ImportRowIssue>,
    pub warnings: Vec<String>,
    pub duplicate_rows: Vec<usize>,
    pub can_save: bool,
}

pub struct ImportResult {
    pub created: usize,
    pub question_ids: Vec<Uuid>,
    pub errors: Vec<ImportRowIssue>,
}

pub(crate) async fn get_template(
    format: TemplateFormat,
    layout: Option<TemplateLayout>,
    counts: TypeCounts,
) -> Result<ImportTemplate, ExamError> {
    tokio::task::spawn_blocking(move || build_template(format, layout, counts))
        .await
        .map_err(|err| ExamError::internal(format!("template blocking task failed: {err}")))?
}

pub(crate) async fn preview_import(
    state: &ExamState,
    user: &AuthenticatedUser,
    input: ImportInput,
) -> Result<ImportPreview, ExamError> {
    let analysis = analyse_import(state, user, input, false).await?;
    let mut counts = TypeCounts::default();
    let mut points = TypePoints::default();
    let mut total_points = 0.0_f64;
    for q in &analysis.good {
        counts.add_one(q.question_type);
        points.add(q.question_type, q.points);
        total_points += q.points;
    }
    let mut warnings = analysis.warnings;
    warnings.extend(count_warnings(&counts));
    let can_save = analysis.errors.is_empty() && analysis.duplicates.is_empty();
    Ok(ImportPreview {
        identity: analysis.identity,
        author_name: None,
        counts,
        points,
        total_points,
        total: analysis.rows,
        errors: analysis.errors,
        warnings,
        duplicate_rows: analysis.duplicates,
        can_save,
    })
}

fn assert_ready_to_save(
    analysis: &ImportAnalysis,
    confirm_duplicates: bool,
) -> Result<Uuid, ExamError> {
    if !analysis.errors.is_empty() {
        let lines: Vec<String> = analysis
            .errors
            .iter()
            .map(|e| format!("baris {}: {}", e.row, e.reason))
            .collect();
        return Err(ExamError::bad_request(format!(
            "Impor dibatalkan: {}",
            lines.join("; ")
        )));
    }
    if !analysis.duplicates.is_empty() && !confirm_duplicates {
        let rows: Vec<String> = analysis
            .duplicates
            .iter()
            .map(ToString::to_string)
            .collect();
        return Err(ExamError::conflict(
            "DUPLICATE_QUESTIONS",
            format!("Soal ganda ditemukan: baris {}", rows.join(", ")),
        ));
    }
    analysis
        .author_employee_id
        .ok_or_else(|| ExamError::bad_request("NIK guru tidak ditemukan"))
}

pub(crate) async fn execute_import(
    state: &ExamState,
    user: &AuthenticatedUser,
    input: ImportInput,
) -> Result<ImportResult, ExamError> {
    let confirm_duplicates = input.confirm_duplicates;
    let user_id = user.user_uuid()?;
    let mut analysis = analyse_import(state, user, input, true).await?;
    let author_employee_id = assert_ready_to_save(&analysis, confirm_duplicates)?;
    upload_and_substitute_images(state, user_id, analysis.images, &mut analysis.good).await?;

    let inputs: Vec<NewQuestionInput> = analysis
        .good
        .into_iter()
        .map(|q| NewQuestionInput {
            package_id: analysis.pkg.package.id,
            subject_id: analysis.pkg.package.subject_id,
            grade_id: analysis.pkg.package.grade_id,
            author_employee_id,
            question_type: q.question_type,
            created_by_id: user_id,
            body_html: q.body_html,
            content: q.content,
            points: q.points,
            copied_from_question_id: None,
            copied_from_version: None,
        })
        .collect();
    let added_len = inputs.len();
    let updated = add_questions_atomic(
        &state.pool,
        analysis.pkg.package.id,
        PackageEdit {
            expected: analysis.pkg.package.status,
            next: analysis.next,
        },
        &inputs,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))?;
    let start = updated.items.len().saturating_sub(added_len);
    let question_ids: Vec<Uuid> = updated.items[start..]
        .iter()
        .map(|item| item.question_id)
        .collect();
    Ok(ImportResult {
        created: question_ids.len(),
        question_ids,
        errors: Vec::new(),
    })
}
