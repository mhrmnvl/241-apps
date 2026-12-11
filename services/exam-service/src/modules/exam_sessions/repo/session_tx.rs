use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::absence_gap::ABSENCE_LOCK_MS;
use crate::modules::exam_sessions::domain::{ExamClient, ExamSession, ExamSessionStatus};

use super::session_patch::{
    PatchNullable, SessionPatch, lock_session_tx, update_session_with_patch,
};

fn same_device_patch(cur: &ExamSession, client: ExamClient, now: DateTime<Utc>) -> SessionPatch {
    SessionPatch {
        client: Some(client),
        requires_token_reentry: cur.requires_token_reentry.then_some(false),
        absent_since: if cur.requires_token_reentry {
            PatchNullable::Clear
        } else {
            PatchNullable::Keep
        },
        last_seen_at: if cur.requires_token_reentry {
            PatchNullable::Set(now)
        } else {
            PatchNullable::Keep
        },
        ..SessionPatch::default()
    }
}

pub async fn resume_or_bind_device_tx(
    pool: &PgPool,
    session_id: Uuid,
    client: ExamClient,
    device_id: &str,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let mut tx = pool.begin().await?;
    let cur = lock_session_tx(&mut tx, session_id)
        .await?
        .ok_or_else(|| ExamError::conflict("CONFLICT", "Ujian sudah dikumpulkan"))?;
    if cur.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict("CONFLICT", "Ujian sudah dikumpulkan"));
    }
    if cur.device_id.as_deref() == Some(device_id) {
        if !cur.requires_token_reentry && cur.client == client {
            tx.commit().await?;
            return Ok(cur);
        }
        let patch = same_device_patch(&cur, client, now);
        let updated = update_session_with_patch(&mut tx, &cur, &patch).await?;
        tx.commit().await?;
        return Ok(updated);
    }
    if cur.device_id.is_some() {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi aktif di perangkat lain. Minta pengawas melepas sesi",
        ));
    }
    let patch = SessionPatch {
        device_id: PatchNullable::Set(device_id.to_owned()),
        client: Some(client),
        ..SessionPatch::default()
    };
    let bound = update_session_with_patch(&mut tx, &cur, &patch).await?;
    tx.commit().await?;
    Ok(bound)
}

fn assert_resumable_unlocked(
    cur: &ExamSession,
    device_id: &str,
    code_ok: bool,
) -> Result<(), ExamError> {
    if cur.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi ujian sudah dikumpulkan",
        ));
    }
    if cur.device_id.as_deref().is_some_and(|b| b != device_id) {
        return Err(ExamError::conflict(
            "REBIND",
            "Sesi aktif di perangkat lain. Minta pengawas melepas sesi",
        ));
    }
    if !code_ok {
        return Err(ExamError::forbidden_code(
            "TOKEN_REENTRY_REQUIRED",
            "Token ujian salah",
        ));
    }
    Ok(())
}

pub async fn resume_session_tx(
    pool: &PgPool,
    session_id: Uuid,
    device_id: &str,
    client: ExamClient,
    code_ok: bool,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let mut tx = pool.begin().await?;
    let cur = lock_session_tx(&mut tx, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found_code("SESSION_LOST", "Sesi ujian tidak ditemukan"))?;
    if cur.locked_by_violation {
        return Err(ExamError::forbidden_code(
            "SESSION_LOCKED_BY_VIOLATION",
            "Sesi terkunci karena pelanggaran. Hubungi Teknisi Ruangan",
        ));
    }
    if let Some(absent_since) = cur.absent_since
        && (now - absent_since).num_milliseconds() >= ABSENCE_LOCK_MS
    {
        let lock_patch = SessionPatch {
            locked_by_violation: Some(true),
            ..SessionPatch::default()
        };
        let _ = update_session_with_patch(&mut tx, &cur, &lock_patch).await?;
        tx.commit().await?;
        return Err(ExamError::forbidden_code(
            "SESSION_LOCKED_BY_ABSENCE",
            "Sesi terkunci karena meninggalkan ujian lebih dari 5 menit. Hubungi Teknisi Ruangan",
        ));
    }
    assert_resumable_unlocked(&cur, device_id, code_ok)?;
    let patch = SessionPatch {
        requires_token_reentry: Some(false),
        absent_since: PatchNullable::Clear,
        last_seen_at: PatchNullable::Set(now),
        client: Some(client),
        ..SessionPatch::default()
    };
    let resumed = update_session_with_patch(&mut tx, &cur, &patch).await?;
    tx.commit().await?;
    Ok(resumed)
}
