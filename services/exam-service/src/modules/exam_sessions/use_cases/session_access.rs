use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::{finalize, lifecycle_gate};

#[derive(Debug, Clone)]
pub struct SessionActor {
    pub user_id: Uuid,
    pub device_id: String,
}

fn assert_not_gated(session: &ExamSession) -> Result<(), ExamError> {
    if session.locked_by_violation {
        return Err(ExamError::forbidden_code(
            "SESSION_LOCKED_BY_VIOLATION",
            "Sesi terkunci karena pelanggaran. Hubungi Teknisi Ruangan",
        ));
    }
    if session.requires_token_reentry {
        return Err(ExamError::forbidden_code(
            "TOKEN_REENTRY_REQUIRED",
            "Masukkan token ujian untuk melanjutkan",
        ));
    }
    Ok(())
}

pub async fn load_owned(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let session = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .filter(|s| s.user_id == actor.user_id)
        .ok_or_else(|| ExamError::not_found_code("SESSION_LOST", "Sesi ujian tidak ditemukan"))?;
    let current = finalize::finalize_if_due(state, session, now).await?;
    lifecycle_gate::assert_session_open(state, &current, now, None).await?;
    if current.status == ExamSessionStatus::InProgress
        && current.device_id.as_deref() != Some(actor.device_id.as_str())
    {
        let message = if current.device_id.is_none() {
            "Sesi dilepas. Mulai ujian lagi"
        } else {
            "Sesi aktif di perangkat lain. Minta pengawas melepas sesi"
        };
        return Err(ExamError::conflict("SESSION_LOST", message));
    }
    Ok(current)
}

pub async fn load_writable(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let session = load_owned(state, actor, session_id, now).await?;
    assert_not_gated(&session)?;
    Ok(session)
}

pub async fn load_readable(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let session = load_writable(state, actor, session_id, now).await?;
    if now >= session.finalize_at {
        return Err(ExamError::conflict(
            "SESSION_LOST",
            "Waktu ujian sudah berakhir",
        ));
    }
    Ok(session)
}
