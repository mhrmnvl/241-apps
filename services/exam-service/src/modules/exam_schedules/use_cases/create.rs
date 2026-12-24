use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_activities::{
    ActivityEventRef, ActivityRuleCheck, ActivityTokenMode, assert_type_allowed,
};
use crate::modules::exam_packages::{assert_can_schedule, find_package_detail};
use crate::modules::exam_schedules::domain::{
    ExamSchedule, ScheduleWindow, assert_window_not_past, validate_min_submit_minutes,
    validate_schedule_window,
};
use crate::modules::exam_schedules::dtos::CreateExamScheduleRequest;
use crate::modules::exam_schedules::repo;
use crate::modules::exam_schedules::repo::write::NewExamSchedule;
use crate::platform::academic::{ClassroomDetail, SemesterContext};
use crate::shared::schedule_scope::ScheduleScopeTarget;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::scope_for;

async fn load_classroom_and_semester(
    state: &ExamState,
    classroom_id: Uuid,
    package_grade_id: Uuid,
) -> Result<(SemesterContext, ClassroomDetail), AppError> {
    let semester = state
        .academic
        .active_semester()
        .await?
        .ok_or_else(|| AppError::conflict("NO_ACTIVE_SEMESTER"))?;
    let classroom = state
        .academic
        .classrooms_by_ids(&[classroom_id])
        .await?
        .into_iter()
        .find(|c| c.id == classroom_id)
        .ok_or_else(|| AppError::not_found("CLASSROOM_NOT_FOUND"))?;
    if classroom.grade_id != package_grade_id {
        return Err(AppError::bad_request("CLASSROOM_GRADE_MISMATCH"));
    }
    if classroom.academic_year_id != semester.academic_year_id {
        return Err(AppError::bad_request("CLASSROOM_NOT_IN_ACTIVE_YEAR"));
    }
    Ok((semester, classroom))
}

async fn load_optional_event(
    state: &ExamState,
    event_id: Option<Uuid>,
) -> Result<Option<ActivityEventRef>, AppError> {
    let Some(id) = event_id else {
        return Ok(None);
    };
    let found = repo::find_event_ref(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_EVENT_NOT_FOUND"))?;
    Ok(Some(found))
}

async fn authorize_create(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: &CreateExamScheduleRequest,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    let event = load_optional_event(state, req.event_id).await?;
    assert_type_allowed(&ActivityRuleCheck {
        exam_type: req.exam_type,
        preset_name: req.exam_type,
        token_mode: ActivityTokenMode::Rotating,
        manage_all: has_permission(user, "exam-schedules.manage-all"),
        can_manage_events: has_permission(user, "exam-events.manage"),
        event: event.as_ref(),
        event_id: req.event_id,
        semester_id,
        starts_at: req.starts_at,
        ends_at: req.ends_at,
    })?;
    let mut scope = scope_for(state, user)?;
    scope
        .assert_can_manage_schedule(&ScheduleScopeTarget {
            exam_type: req.exam_type,
            is_makeup: false,
            subject_id,
            classroom_id: req.classroom_id,
            semester_id,
            created_by_id: None,
        })
        .await
}

pub(crate) async fn create_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: CreateExamScheduleRequest,
) -> Result<ExamSchedule, AppError> {
    validate_min_submit_minutes(req.min_submit_minutes)?;
    validate_schedule_window(ScheduleWindow {
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        duration_minutes: req.duration_minutes,
    })?;
    assert_window_not_past(req.ends_at, Timestamp::now())?;

    let pkg = find_package_detail(&state.pool, req.package_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_PACKAGE_NOT_FOUND"))?;
    assert_can_schedule(pkg.package.status)?;
    let (semester, _) =
        load_classroom_and_semester(state, req.classroom_id, pkg.package.grade_id).await?;
    authorize_create(state, user, &req, pkg.package.subject_id, semester.id).await?;

    let created = repo::write::create_and_lock_package(
        &state.pool,
        &NewExamSchedule {
            package_id: req.package_id,
            classroom_id: req.classroom_id,
            semester_id: semester.id,
            event_id: req.event_id,
            starts_at: req.starts_at,
            ends_at: req.ends_at,
            duration_minutes: req.duration_minutes,
            min_submit_minutes: req.min_submit_minutes.unwrap_or(0),
            exam_type: req.exam_type,
            created_by_id: user.user_uuid()?,
        },
    )
    .await?;
    created.ok_or_else(|| AppError::not_found("EXAM_PACKAGE_NOT_FOUND"))
}
