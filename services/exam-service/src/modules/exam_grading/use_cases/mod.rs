pub(crate) mod grade_answer;
pub(crate) mod list_schedules;
pub(crate) mod list_sessions;
pub(crate) mod publish_scores;
pub(crate) mod session_detail;
pub(crate) mod session_rows;

use std::collections::HashMap;
use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::{find_package_status, load_paper_sources_for_package};
use crate::modules::exam_schedules::{ExamSchedule, find_schedule_by_id};
use crate::modules::questions::PaperSource;
use crate::shared::grading_scope::GradingScope;
use crate::state::ExamState;

#[derive(Debug, Clone)]
pub(crate) struct StudentLabel {
    pub(crate) name: Option<String>,
    pub(crate) nis: Option<String>,
}

pub(crate) struct PaginatedResult<T> {
    pub(crate) data: Vec<T>,
    pub(crate) total: i64,
    pub(crate) page: i64,
    pub(crate) limit: i64,
}

pub(crate) fn session_in_progress_error() -> ExamError {
    ExamError::Platform(AppError::Conflict {
        code: None,
        message: "Sesi ujian belum selesai".to_owned(),
    })
}

pub(crate) async fn read_scope(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<GradingScope, ExamError> {
    GradingScope::for_read(Arc::clone(&state.hr), Arc::clone(&state.academic), user).await
}

pub(crate) async fn write_scope(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<GradingScope, ExamError> {
    GradingScope::for_write(Arc::clone(&state.hr), Arc::clone(&state.academic), user).await
}

pub(crate) async fn authorize_read_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
) -> Result<ExamSchedule, ExamError> {
    let schedule = find_schedule_by_id(&state.pool, schedule_id).await?;
    let mut scope = read_scope(state, user).await?;
    let Some(schedule) = schedule else {
        return Err(ExamError::not_found("Jadwal tidak ditemukan"));
    };
    let subject_id = schedule.subject_id.unwrap_or_else(Uuid::nil);
    if !scope
        .allows(subject_id, schedule.classroom_id, schedule.semester_id)
        .await?
    {
        return Err(ExamError::not_found("Jadwal tidak ditemukan"));
    }
    Ok(schedule)
}

pub(crate) async fn load_paper_sources_for_schedule(
    state: &ExamState,
    schedule_id: Uuid,
) -> Result<Vec<PaperSource>, ExamError> {
    let schedule = find_schedule_by_id(&state.pool, schedule_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal ujian tidak ditemukan"))?;
    let package_id = schedule
        .package_id
        .ok_or_else(|| ExamError::not_found("Paket soal tidak ditemukan"))?;
    if find_package_status(&state.pool, package_id)
        .await?
        .is_none()
    {
        return Err(ExamError::not_found("Paket soal tidak ditemukan"));
    }
    load_paper_sources_for_package(&state.pool, package_id).await
}

pub(crate) async fn student_refs_by_ids(
    state: &ExamState,
    student_ids: &[Uuid],
) -> Result<HashMap<Uuid, StudentLabel>, ExamError> {
    if student_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let students = state.student.students_by_ids(student_ids).await?;
    if students.is_empty() {
        return Ok(HashMap::new());
    }
    let user_ids: Vec<Uuid> = students.iter().map(|s| s.user_id).collect();
    let profiles = state
        .identity_directory
        .profiles_by_user_ids(&user_ids)
        .await?;
    let names: HashMap<Uuid, String> = profiles.into_iter().map(|p| (p.user_id, p.name)).collect();
    Ok(students
        .into_iter()
        .map(|s| {
            let name = names.get(&s.user_id).cloned();
            (
                s.id,
                StudentLabel {
                    name,
                    nis: Some(s.nis),
                },
            )
        })
        .collect())
}

pub(crate) async fn best_effort_participant_numbers(
    state: &ExamState,
    student_ids: &[Uuid],
    semester_id: Uuid,
) -> HashMap<Uuid, String> {
    if student_ids.is_empty() {
        return HashMap::new();
    }
    state
        .student
        .lookup_participant_numbers(student_ids, semester_id)
        .await
        .unwrap_or_default()
}
