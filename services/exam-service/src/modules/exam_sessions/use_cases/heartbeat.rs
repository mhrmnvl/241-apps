use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::ExamSessionStatus;
use crate::modules::exam_sessions::dto::SessionHeartbeatDto;
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

pub(crate) async fn session_heartbeat(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: Timestamp,
) -> Result<SessionHeartbeatDto, AppError> {
    let session = load_owned(state, actor, session_id, now).await?;
    let patched = if session.status == ExamSessionStatus::InProgress {
        repo::heartbeat_tx::heartbeat_tx(&state.pool, session.id, now)
            .await?
            .unwrap_or(session)
    } else {
        session
    };
    Ok(SessionHeartbeatDto {
        locked_by_violation: patched.locked_by_violation,
        requires_token_reentry: patched.requires_token_reentry,
        absent_since: patched.absent_since,
        deadline: patched.deadline,
        server_time: now,
    })
}
