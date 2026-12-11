use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::domain::ExamSessionStatus;
use crate::modules::exam_sessions::domain::session_times::{
    MAX_SUSPENSION_SECONDS, MIN_SUSPENSION_SECONDS,
};
use crate::modules::exam_sessions::dtos::{SessionSuspensionDto, SessionSuspensionRequest};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

fn validate_suspension(req: &SessionSuspensionRequest) -> Result<(), ExamError> {
    if !(MIN_SUSPENSION_SECONDS..=MAX_SUSPENSION_SECONDS).contains(&req.seconds) {
        return Err(ExamError::bad_request(
            "Durasi jeda harus 1 sampai 900 detik",
        ));
    }
    if req.client_id.get_version_num() != 4 {
        return Err(ExamError::bad_request("clientId harus UUID v4"));
    }
    Ok(())
}

pub async fn suspend_session(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SessionSuspensionRequest,
    now: DateTime<Utc>,
) -> Result<SessionSuspensionDto, ExamError> {
    validate_suspension(&req)?;
    let session = load_owned(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "WINDOW_CLOSED",
            "Sesi ujian tidak sedang berjalan",
        ));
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
