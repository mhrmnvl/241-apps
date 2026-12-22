use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::repo::lockout_repo as repo;
use crate::modules::audit_logs::domain::IngestAuditLogDto;
use crate::modules::audit_logs::use_cases::ingest::record_audit_log;

fn locked(until: Timestamp, now: Timestamp) -> AppError {
    let minutes = (until.duration_since(now).as_millis().max(1) + 59_999) / 60_000;
    AppError::TooManyRequests {
        code: Some("ACCOUNT_LOCKED".to_owned()),
        message: format!("Terlalu banyak percobaan login. Coba lagi dalam {minutes} menit."),
    }
}

pub async fn ensure_not_locked(pool: &PgPool, id: Uuid, now: Timestamp) -> Result<(), AppError> {
    if let Some(until) = repo::deadline(pool, id).await?.filter(|at| *at > now) {
        return Err(locked(until, now));
    }
    Ok(())
}

pub async fn record_failure(pool: &PgPool, id: Uuid, now: Timestamp) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let result = repo::fail(&mut tx, id, now).await?;
    if let Some(Some(until)) = result {
        audit(&mut tx, id, None, "ACCOUNT_LOCKED").await?;
        tx.commit().await?;
        return Err(locked(until.to_jiff(), now));
    }
    tx.commit().await?;
    if result.is_none() {
        ensure_not_locked(pool, id, now).await?;
    }
    Ok(())
}

pub async fn reset(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    if let Some(until) = repo::reset_if_unlocked(&mut tx, id).await? {
        return Err(locked(until, Timestamp::now()));
    }
    tx.commit().await?;
    Ok(())
}

pub async fn unlock(
    conn: &mut PgConnection,
    id: Uuid,
    actor: Option<Uuid>,
) -> Result<(), AppError> {
    if repo::clear(conn, id).await? {
        audit(conn, id, actor, "ACCOUNT_UNLOCKED").await?;
    }
    Ok(())
}

async fn audit(
    conn: &mut PgConnection,
    id: Uuid,
    actor: Option<Uuid>,
    action: &str,
) -> Result<(), AppError> {
    record_audit_log(
        conn,
        &IngestAuditLogDto {
            user_id: actor,
            action: action.to_owned(),
            resource: "users".to_owned(),
            resource_id: Some(id),
            metadata: None,
            ip_address: None,
            user_agent: None,
        },
    )
    .await?;
    Ok(())
}
