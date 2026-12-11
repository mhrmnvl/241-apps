use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::queries::{CREDENTIAL_CODE_COLUMNS, CREDENTIAL_COLUMNS};
use super::{CredentialRow, CredentialWithCodeRow};
use crate::modules::credentials::domain::{CredentialStatus, PresenceSubjectType};

#[derive(FromRow)]
struct LockedCardRow {
    user_id: Uuid,
    subject_type: String,
    status: String,
}

struct NewCredentialParams<'a> {
    user_id: Uuid,
    subject_type: &'a str,
    code: &'a str,
    issued_by: Uuid,
    issued_at: DateTime<Utc>,
}

async fn insert_card_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: NewCredentialParams<'_>,
) -> Result<CredentialWithCodeRow, AppError> {
    let sql = format!(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at, issued_by) \
         VALUES ($1, $2, $3, 'ACTIVE', $4, $5) \
         RETURNING {CREDENTIAL_CODE_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(params.user_id)
        .bind(params.subject_type)
        .bind(params.code)
        .bind(params.issued_at)
        .bind(params.issued_by)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_insert_error)
}

fn map_insert_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        if db_err.constraint() == Some("presence_credentials_active_user_key") {
            return AppError::conflict(
                "ACTIVE_CREDENTIAL_EXISTS",
                "Pengguna sudah memiliki kartu presensi aktif",
            );
        }
        return AppError::conflict(
            "DUPLICATE_CREDENTIAL",
            "Kode kartu presensi sudah digunakan",
        );
    }
    AppError::from(err)
}

pub(in crate::modules::credentials) async fn insert_active(
    pool: &PgPool,
    user_id: Uuid,
    subject_type: PresenceSubjectType,
    code: &str,
    issued_by: Uuid,
    issued_at: DateTime<Utc>,
) -> Result<CredentialWithCodeRow, AppError> {
    let sql = format!(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at, issued_by) \
         VALUES ($1, $2, $3, 'ACTIVE', $4, $5) \
         RETURNING {CREDENTIAL_CODE_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(subject_type.as_str())
        .bind(code)
        .bind(issued_at)
        .bind(issued_by)
        .fetch_one(pool)
        .await
        .map_err(map_insert_error)
}

pub(in crate::modules::credentials) async fn revoke_active(
    pool: &PgPool,
    id: Uuid,
    reason: &str,
    revoked_at: DateTime<Utc>,
) -> Result<CredentialRow, AppError> {
    let mut tx = pool.begin().await?;
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM presence_credentials \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let current = status.ok_or_else(|| AppError::not_found("Kartu presensi tidak ditemukan"))?;
    if current != CredentialStatus::Active.as_str() {
        return Err(AppError::conflict(
            "CREDENTIAL_INACTIVE",
            "Hanya kartu presensi aktif yang dapat dicabut",
        ));
    }
    let update_sql = format!(
        "UPDATE presence_credentials \
         SET status = 'REVOKED', revoked_at = $2, revoked_reason = $3, updated_at = now() \
         WHERE id = $1 \
         RETURNING {CREDENTIAL_COLUMNS}"
    );
    let updated: CredentialRow = sqlx::query_as(sqlx::AssertSqlSafe(update_sql))
        .bind(id)
        .bind(revoked_at)
        .bind(reason)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(updated)
}

pub(in crate::modules::credentials) async fn replace_active(
    pool: &PgPool,
    old_id: Uuid,
    new_code: &str,
    reason: &str,
    issued_by: Uuid,
    now: DateTime<Utc>,
) -> Result<CredentialWithCodeRow, AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<LockedCardRow> = sqlx::query_as(
        "SELECT user_id, subject_type, status \
         FROM presence_credentials \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(old_id)
    .fetch_optional(&mut *tx)
    .await?;
    let old = locked.ok_or_else(|| AppError::not_found("Kartu presensi tidak ditemukan"))?;
    if old.status != CredentialStatus::Active.as_str() {
        return Err(AppError::conflict(
            "CREDENTIAL_INACTIVE",
            "Hanya kartu presensi aktif yang dapat diganti",
        ));
    }

    sqlx::query(
        "UPDATE presence_credentials \
         SET status = 'REPLACED', revoked_at = $2, revoked_reason = $3, updated_at = now() \
         WHERE id = $1",
    )
    .bind(old_id)
    .bind(now)
    .bind(reason)
    .execute(&mut *tx)
    .await?;

    let new_row = insert_card_in_tx(
        &mut tx,
        NewCredentialParams {
            user_id: old.user_id,
            subject_type: &old.subject_type,
            code: new_code,
            issued_by,
            issued_at: now,
        },
    )
    .await?;

    sqlx::query(
        "UPDATE presence_credentials \
         SET replaced_by_id = $2, updated_at = now() \
         WHERE id = $1",
    )
    .bind(old_id)
    .bind(new_row.id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(new_row)
}
