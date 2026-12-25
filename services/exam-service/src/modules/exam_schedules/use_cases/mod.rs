pub(crate) mod access_code;
pub(crate) mod create;
pub(crate) mod makeup_candidates;
pub(crate) mod makeup_scope;
pub(crate) mod makeups;
pub(crate) mod mutate;
pub(crate) mod participants;
pub(crate) mod queries;
pub(crate) mod read;

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_schedules::domain::{ExamSchedule, ExamScheduleKind};
use crate::modules::exam_schedules::repo;
use crate::shared::schedule_scope::{ScheduleScope, ScheduleScopeTarget};
use crate::state::ExamState;

pub use queries::{
    ExamScheduleGradingQuery, PaginatedSchedules, find_makeups_for_student, find_makeups_of,
    find_participation, find_schedule_by_id, find_schedules_by_ids, find_schedules_for_classroom,
    find_schedules_for_grading, list_offline_by_semester, list_schedule_ids_by_package,
    list_schedule_participants, list_schedules_for_event_window,
};

pub(crate) struct StudentLabel {
    pub(crate) name: Option<String>,
    pub(crate) nis: Option<String>,
}

pub(crate) fn scope_for(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<ScheduleScope, AppError> {
    ScheduleScope::for_user(
        Arc::clone(&state.employee),
        Arc::clone(&state.academic),
        user,
    )
}

pub(crate) fn scope_target(schedule: &ExamSchedule) -> ScheduleScopeTarget {
    ScheduleScopeTarget {
        exam_type: schedule.exam_type,
        is_makeup: schedule.kind == ExamScheduleKind::Makeup,
        subject_id: schedule.subject_id.unwrap_or_else(Uuid::nil),
        classroom_id: schedule.classroom_id,
        semester_id: schedule.semester_id,
        created_by_id: Some(schedule.created_by_id),
    }
}

pub(crate) async fn assert_manageable_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamSchedule, AppError> {
    let existing = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"))?;
    let mut scope = scope_for(state, user)?;
    scope
        .assert_can_manage_schedule(&scope_target(&existing))
        .await?;
    Ok(existing)
}

pub(crate) async fn with_classroom_names(
    state: &ExamState,
    rows: Vec<ExamSchedule>,
) -> Result<Vec<(ExamSchedule, Option<String>)>, AppError> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.classroom_id).collect();
    let rooms = state.academic.classrooms_by_ids(&ids).await?;
    let by_id: HashMap<Uuid, Option<String>> = rooms.into_iter().map(|r| (r.id, r.name)).collect();
    Ok(rows
        .into_iter()
        .map(|row| {
            let name = by_id.get(&row.classroom_id).cloned().flatten();
            (row, name)
        })
        .collect())
}

pub(crate) async fn student_refs_by_ids(
    state: &ExamState,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, StudentLabel>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let students = state.student.students_by_ids(ids).await?;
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

pub(crate) fn compare_student_labels(
    a_name: Option<&str>,
    a_nis: Option<&str>,
    a_id: Uuid,
    b_name: Option<&str>,
    b_nis: Option<&str>,
    b_id: Uuid,
) -> Ordering {
    let left = a_name.or(a_nis).unwrap_or("");
    let right = b_name.or(b_nis).unwrap_or("");
    left.to_lowercase()
        .cmp(&right.to_lowercase())
        .then_with(|| left.cmp(right))
        .then_with(|| a_id.cmp(&b_id))
}
