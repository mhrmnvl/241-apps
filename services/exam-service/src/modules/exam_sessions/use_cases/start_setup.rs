use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::clients::student::EnrollmentSummary;
use crate::modules::exam_rooms::ExamRoomSeat;
use crate::modules::exam_schedules::{ExamSchedule, find_schedule_by_id};
use crate::modules::exam_sessions::domain::client_gate::{LateGateInput, assert_not_late};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::dto::StartSessionRequest;
use crate::shared::policy::{ExamPolicy, ExamType, default_policy, try_parse_policy};
use crate::state::ExamState;

use super::lifecycle_gate;
use super::start_guards::assert_schedule_eligibility;

pub(crate) fn validate_start_input(req: &StartSessionRequest) -> Result<(), AppError> {
    let code_len = req.access_code.chars().count();
    let dev_len = req.device_id.chars().count();
    if code_len == 0 || code_len > 20 {
        return Err(AppError::bad_request("FIELD_INVALID").with("field", "examToken"));
    }
    if req.device_id.trim().is_empty() || dev_len > 100 {
        return Err(AppError::bad_request("DEVICE_ID_REQUIRED"));
    }
    Ok(())
}

pub(crate) async fn load_student_and_schedule(
    state: &ExamState,
    user_id: Uuid,
    schedule_id: Uuid,
) -> Result<(Uuid, EnrollmentSummary, ExamSchedule), AppError> {
    let student_id = state
        .student
        .find_student_id_by_user_id(user_id)
        .await?
        .ok_or_else(|| AppError::forbidden("NOT_A_STUDENT_ACCOUNT"))?;
    let enrollment = state
        .student
        .find_active_enrollment(student_id, None)
        .await?
        .ok_or_else(|| AppError::forbidden("NOT_IN_ACTIVE_CLASSROOM"))?;
    let schedule = find_schedule_by_id(&state.pool, schedule_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"))?;
    assert_schedule_eligibility(
        state,
        &schedule,
        student_id,
        enrollment.classroom_id,
        enrollment.semester_id,
    )
    .await?;
    Ok((student_id, enrollment, schedule))
}

pub(crate) fn check_late_if_event(
    event_id: Option<Uuid>,
    schedule: &ExamSchedule,
    policy: &ExamPolicy,
    existing: Option<&ExamSession>,
    seat: Option<&ExamRoomSeat>,
    now: Timestamp,
) -> Result<(), AppError> {
    if event_id.is_none() {
        return Ok(());
    }
    assert_not_late(LateGateInput {
        now,
        schedule_starts_at: schedule.starts_at,
        late_tolerance_minutes: policy.late_tolerance_minutes,
        allow_late_entry: existing.is_some_and(|e| e.allow_late_entry)
            || seat.is_some_and(|s| s.allow_late_entry),
        started_at: existing.map(|e| e.started_at),
    })
}

pub(crate) async fn assert_window_and_policy(
    state: &ExamState,
    schedule: &ExamSchedule,
    existing: Option<&ExamSession>,
    stu_ctx: (Uuid, Uuid),
    now: Timestamp,
) -> Result<ExamPolicy, AppError> {
    if let Some(ex) = existing
        && ex.status == ExamSessionStatus::InProgress
    {
        lifecycle_gate::assert_session_open(state, ex, now, Some(stu_ctx)).await?;
    } else {
        lifecycle_gate::assert_open(state, schedule, now, None, Some(stu_ctx)).await?;
    }
    let base = default_policy(ExamType::Midterm);
    Ok(schedule
        .activity_policy
        .as_ref()
        .and_then(|v| try_parse_policy(v, base))
        .unwrap_or(base))
}
