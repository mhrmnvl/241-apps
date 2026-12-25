use std::collections::{HashMap, HashSet};

use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::domain::{
    ExamScoreDto, ExamScoreReceiptDto, ReceiveExamScoreInput, validate_receive_exam_score,
};
use super::repo::{self, ExamScorePageFilter, ExamScoreRow};
use crate::shared::exam_sync::{ExamSyncInput, sync_exam_score_to_assessment};
use crate::state::AssessmentState;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ListExamScoresFilter {
    pub semester: Option<Uuid>,
    pub grade: Option<Uuid>,
    pub classroom: Option<Uuid>,
    pub subject: Option<Uuid>,
}

pub(crate) async fn upsert_exam_score(
    state: &AssessmentState,
    input: ReceiveExamScoreInput,
) -> Result<ExamScoreReceiptDto, AppError> {
    let validated = validate_receive_exam_score(input)?;
    let stored = repo::upsert_exam_score(&state.pool, &validated).await?;
    let sync_input = ExamSyncInput {
        enrollment_id: stored.enrollment_id,
        classroom_id: stored.classroom_id,
        subject_id: stored.subject_id,
        semester_id: stored.semester_id,
        exam_title: stored.exam_title,
        event_id: stored.event_id,
        event_name: stored.event_name,
        exam_type: stored.exam_type,
        score: stored.score,
    };
    sync_exam_score_to_assessment(
        &state.pool,
        state.academic.as_ref(),
        state.enrollments.as_ref(),
        &sync_input,
    )
    .await?;
    Ok(ExamScoreReceiptDto {
        id: stored.id,
        exam_session_id: stored.exam_session_id,
    })
}

pub(super) async fn resolve_read_scope(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    requested_semester_id: Option<Uuid>,
) -> Result<(Option<Uuid>, Option<Vec<(Uuid, Uuid)>>), AppError> {
    if assert_permissions(user, &["exam-scores.read-all"]).is_ok() {
        return Ok((requested_semester_id, None));
    }
    let semester_id = match requested_semester_id {
        Some(id) => Some(id),
        None => state
            .academic
            .find_active_semester()
            .await?
            .map(|sem| sem.id),
    };
    let Some(sem_id) = semester_id else {
        return Ok((None, Some(Vec::new())));
    };
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Ok((Some(sem_id), Some(Vec::new())));
    };
    let assignments = state
        .academic
        .list_teaching_assignments_by_employee(employee_id, sem_id)
        .await?;
    let mut seen = HashSet::with_capacity(assignments.len());
    let mut pairs = Vec::with_capacity(assignments.len());
    for assignment in assignments {
        let pair = (assignment.classroom_id, assignment.subject_id);
        if seen.insert(pair) {
            pairs.push(pair);
        }
    }
    Ok((Some(sem_id), Some(pairs)))
}

pub(super) async fn fetch_classroom_names(
    state: &AssessmentState,
    ids: &[Uuid],
) -> HashMap<Uuid, String> {
    match state.academic.list_classrooms(ids).await {
        Ok(rooms) => rooms
            .into_iter()
            .filter_map(|room| room.name.or(room.code).map(|label| (room.id, label)))
            .collect(),
        Err(err) => {
            tracing::warn!(error = %err, "classroom names unavailable for exam scores");
            HashMap::new()
        }
    }
}

async fn fetch_student_genders(
    state: &AssessmentState,
    rows: &[ExamScoreRow],
) -> HashMap<Uuid, String> {
    let ids: Vec<Uuid> = rows.iter().map(|row| row.enrollment_id).collect();
    match state.enrollments.list_by_ids(&ids).await {
        Ok(enrollments) => enrollments
            .into_iter()
            .filter_map(|enr| enr.student_gender.map(|gender| (enr.id, gender)))
            .collect(),
        Err(err) => {
            tracing::warn!(error = %err, "student genders unavailable for exam scores");
            HashMap::new()
        }
    }
}

fn to_dto(
    row: ExamScoreRow,
    classroom_names: &HashMap<Uuid, String>,
    student_genders: &HashMap<Uuid, String>,
) -> ExamScoreDto {
    let classroom_name = classroom_names.get(&row.classroom_id).cloned();
    let student_gender = student_genders.get(&row.enrollment_id).cloned();
    ExamScoreDto {
        id: row.id,
        exam_session_id: row.exam_session_id,
        enrollment_id: row.enrollment_id,
        student_id: row.student_id,
        student_name: row.student_name,
        student_nis: row.student_nis,
        student_gender,
        grade_id: row.grade_id,
        subject_id: row.subject_id,
        classroom_id: row.classroom_id,
        classroom_name,
        semester_id: row.semester_id,
        exam_title: row.exam_title,
        event_id: row.event_id,
        event_name: row.event_name,
        exam_type: row.exam_type,
        raw_score: row.raw_score,
        max_score: row.max_score,
        score: row.score,
        graded_at: row.graded_at.to_jiff(),
    }
}

pub(crate) async fn list_exam_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    filter: ListExamScoresFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ExamScoreDto>, i64), AppError> {
    let (semester_id, pairs) = resolve_read_scope(state, user, filter.semester).await?;
    let page_filter = ExamScorePageFilter {
        semester_id,
        grade_id: filter.grade,
        classroom_id: filter.classroom,
        subject_id: filter.subject,
        pairs,
    };
    let (rows, total) = repo::find_page(&state.pool, &page_filter, page).await?;
    if rows.is_empty() {
        return Ok((Vec::new(), total));
    }
    let classroom_ids: Vec<Uuid> = rows.iter().map(|row| row.classroom_id).collect();
    let (classroom_names, student_genders) = tokio::join!(
        fetch_classroom_names(state, &classroom_ids),
        fetch_student_genders(state, &rows),
    );
    let data = rows
        .into_iter()
        .map(|row| to_dto(row, &classroom_names, &student_genders))
        .collect();
    Ok((data, total))
}
