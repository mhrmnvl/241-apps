use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::auth_scope::ensure_can_manage_assignment;
use crate::modules::assessment::domain::ITEM_NAME_CONFLICT_MSG;
use crate::modules::assessment::domain_exam::{choose_exam_import_type, validate_exam_title};
use crate::modules::assessment::models_scores::{
    ExamImportRowDto, ExamItemImportPreviewDto, ExamItemImportResultDto,
};
use crate::modules::assessment::repo::{adjustments, items};
use crate::modules::assessment::score_writer::ScoreRow;
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::shared::classroom_lock::{ClassScope, load_class_scope};
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

struct LoadedImport {
    ta: TeachingAssignmentDetail,
    class: ClassScope,
    title: String,
    item_name: String,
    item_type: AssessmentType,
    matched: Vec<ExamImportRowDto>,
    unmatched: Vec<ExamImportRowDto>,
}

async fn ensure_import_scope(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    user: &AuthenticatedUser,
) -> Result<TeachingAssignmentDetail, AppError> {
    let assignments = state
        .academic
        .list_teaching_assignments(&[teaching_assignment_id])
        .await?;
    let ta = assignments
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("Penugasan mengajar tidak ditemukan"))?;
    ensure_can_manage_assignment(
        state,
        user,
        teaching_assignment_id,
        "Anda hanya bisa mengimpor nilai ujian ke kelas yang Anda ajar",
    )
    .await?;
    Ok(ta)
}

async fn load_import(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    exam_title: &str,
    user: &AuthenticatedUser,
) -> Result<LoadedImport, AppError> {
    let (title, item_name) = validate_exam_title(exam_title)?;
    let ta = ensure_import_scope(state, teaching_assignment_id, user).await?;
    let (rows, class) = tokio::try_join!(
        adjustments::find_exam_scores_for_scope(
            &state.pool,
            ta.classroom_id,
            ta.subject_id,
            ta.semester_id,
            &title,
        ),
        load_class_scope(state.enrollments.as_ref(), ta.classroom_id, ta.semester_id),
    )?;
    let types: Vec<Option<&str>> = rows.iter().map(|r| r.exam_type.as_deref()).collect();
    let item_type = choose_exam_import_type(&types);
    let mut matched = Vec::new();
    let mut unmatched = Vec::new();
    for row in rows {
        let dto = ExamImportRowDto {
            enrollment_id: row.enrollment_id,
            student_name: row.student_name,
            score: row.score,
        };
        if class.roster.contains(&row.enrollment_id) {
            matched.push(dto);
        } else {
            unmatched.push(dto);
        }
    }
    Ok(LoadedImport {
        ta,
        class,
        title,
        item_name,
        item_type,
        matched,
        unmatched,
    })
}

async fn find_exam_item(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    item_name: &str,
    item_type: AssessmentType,
) -> Result<Option<Uuid>, AppError> {
    let existing = items::find_items_by_assignment(&state.pool, teaching_assignment_id).await?;
    let needle = item_name.trim().to_lowercase();
    let Some(clash) = existing
        .into_iter()
        .find(|item| item.name.trim().to_lowercase() == needle)
    else {
        return Ok(None);
    };
    if AssessmentType::from_db(&clash.assessment_type)? != item_type {
        return Err(AppError::bad_request(ITEM_NAME_CONFLICT_MSG));
    }
    Ok(Some(clash.id))
}

pub(crate) async fn list_titles(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    user: &AuthenticatedUser,
) -> Result<Vec<String>, AppError> {
    let ta = ensure_import_scope(state, teaching_assignment_id, user).await?;
    adjustments::list_exam_titles(&state.pool, ta.classroom_id, ta.subject_id, ta.semester_id).await
}

pub(crate) async fn preview_import(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    exam_title: &str,
    user: &AuthenticatedUser,
) -> Result<ExamItemImportPreviewDto, AppError> {
    let loaded = load_import(state, teaching_assignment_id, exam_title, user).await?;
    let item_exists = find_exam_item(state, loaded.ta.id, &loaded.item_name, loaded.item_type)
        .await?
        .is_some();
    Ok(ExamItemImportPreviewDto {
        exam_title: loaded.title,
        item_name: loaded.item_name,
        item_exists,
        matched: loaded.matched,
        unmatched: loaded.unmatched,
    })
}

pub(crate) async fn apply_import(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    exam_title: &str,
    user: &AuthenticatedUser,
) -> Result<ExamItemImportResultDto, AppError> {
    let loaded = load_import(state, teaching_assignment_id, exam_title, user).await?;
    if loaded.matched.is_empty() {
        return Err(AppError::bad_request(
            "Tidak ada nilai ujian ini yang cocok dengan siswa di kelas",
        ));
    }
    let existing = find_exam_item(state, loaded.ta.id, &loaded.item_name, loaded.item_type).await?;
    let rows: Vec<ScoreRow> = loaded
        .matched
        .iter()
        .map(|row| ScoreRow::score(row.enrollment_id, row.score))
        .collect();
    let assessment_item_id = adjustments::apply_exam_import_tx(
        &state.pool,
        &loaded.class,
        loaded.ta.id,
        &loaded.item_name,
        loaded.item_type,
        existing,
        &rows,
    )
    .await?;
    Ok(ExamItemImportResultDto {
        assessment_item_id,
        exam_title: loaded.title,
        applied: loaded.matched.len(),
        unmatched: loaded.unmatched.len(),
    })
}
