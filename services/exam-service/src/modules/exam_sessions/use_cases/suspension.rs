use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::domain::ExamSessionStatus;
use crate::modules::exam_sessions::domain::session_times::{
    MAX_SUSPENSION_SECONDS, MIN_SUSPENSION_SECONDS,
};
use crate::modules::exam_sessions::dto::{SessionSuspensionDto, SessionSuspensionRequest};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

fn validate_suspension(req: &SessionSuspensionRequest) -> Result<(), AppError> {
    if !(MIN_SUSPENSION_SECONDS..=MAX_SUSPENSION_SECONDS).contains(&req.seconds) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "suspensionSeconds")
            .with("min", 1)
            .with("max", 900));
    }
    if req.client_id.get_version_num() != 4 {
        return Err(AppError::bad_request("INVALID_REQUEST").with("field", "clientId"));
    }
    Ok(())
}

pub(crate) async fn suspend_session(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SessionSuspensionRequest,
    now: Timestamp,
) -> Result<SessionSuspensionDto, AppError> {
    validate_suspension(&req)?;
    let session = load_owned(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Err(AppError::conflict("WINDOW_CLOSED").with("windowState", "NOT_RUNNING"));
    }
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id).await?;
    let cid = req.client_id.to_string();
    let out = repo::suspension_tx::suspend_session_tx(
        &state.pool,
        session.id,
        &cid,
        req.seconds,
        schedule.map(|s| s.ends_at),
        now,
    )
    .await?;
    Ok(SessionSuspensionDto {
        deadline: out.deadline,
        finalize_at: out.finalize_at,
        extra_minutes: out.extra_minutes,
        suspended_seconds: req.seconds,
    })
}
