use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::{finalize, lifecycle_gate};

#[derive(Debug, Clone)]
pub(crate) struct SessionActor {
    pub user_id: Uuid,
    pub device_id: String,
}

fn assert_not_gated(session: &ExamSession) -> Result<(), AppError> {
    if session.locked_by_violation {
        return Err(AppError::forbidden("SESSION_LOCKED_BY_VIOLATION"));
    }
    if session.requires_token_reentry {
        return Err(AppError::forbidden("TOKEN_REENTRY_REQUIRED"));
    }
    Ok(())
}

pub(crate) async fn load_owned(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: Timestamp,
) -> Result<ExamSession, AppError> {
    let session = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .filter(|s| s.user_id == actor.user_id)
        .ok_or_else(|| AppError::not_found("SESSION_LOST").with("sessionLoss", "NOT_FOUND"))?;
    let current = finalize::finalize_if_due(state, session, now).await?;
    lifecycle_gate::assert_session_open(state, &current, now, None).await?;
    if current.status == ExamSessionStatus::InProgress
        && current.device_id.as_deref() != Some(actor.device_id.as_str())
    {
        let loss = if current.device_id.is_none() {
            "RELEASED"
        } else {
            "OTHER_DEVICE"
        };
        return Err(AppError::conflict("SESSION_LOST").with("sessionLoss", loss));
    }
    Ok(current)
}

pub(crate) async fn load_writable(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: Timestamp,
) -> Result<ExamSession, AppError> {
    let session = load_owned(state, actor, session_id, now).await?;
    assert_not_gated(&session)?;
    Ok(session)
}

pub(crate) async fn load_readable(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: Timestamp,
) -> Result<ExamSession, AppError> {
    let session = load_writable(state, actor, session_id, now).await?;
    if now >= session.finalize_at {
        return Err(AppError::conflict("SESSION_LOST").with("sessionLoss", "TIME_OVER"));
    }
    Ok(session)
}
