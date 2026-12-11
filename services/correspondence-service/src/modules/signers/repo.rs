use jiff_sqlx::Timestamp as SqlxTs;
use platform_core::error::AppError;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::modules::signers::domain::{
    CorrespondenceSigner, UpdateSignerInput, ValidatedCreateSigner, resolve_signer_flags,
};

const SIGNER_DEFAULT_LOCK_KEY: &str = "correspondence_signer:default";
const SIGNER_COLS: &str = "id, employee_id, user_id, name, title, nip, signature_storage_key, \
    is_default, is_active, created_at, updated_at";
const SIGNER_ALIAS_COLS: &str = "cs.id, cs.employee_id, cs.user_id, cs.name, cs.title, cs.nip, \
    cs.signature_storage_key, cs.is_default, cs.is_active, cs.created_at, cs.updated_at";

fn map_signer(row: &PgRow) -> Result<CorrespondenceSigner, sqlx::Error> {
    Ok(CorrespondenceSigner {
        id: row.try_get("id")?,
        employee_id: row.try_get("employee_id")?,
        user_id: row.try_get("user_id")?,
        name: row.try_get("name")?,
        title: row.try_get("title")?,
        nip: row.try_get("nip")?,
        signature_storage_key: row.try_get("signature_storage_key")?,
        is_default: row.try_get("is_default")?,
        is_active: row.try_get("is_active")?,
        created_at: row.try_get::<SqlxTs, _>("created_at")?.to_jiff(),
        updated_at: row.try_get::<SqlxTs, _>("updated_at")?.to_jiff(),
    })
}

async fn lock_default_slot(tx: &mut Transaction<'_, Postgres>) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(SIGNER_DEFAULT_LOCK_KEY)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn clear_other_defaults(
    tx: &mut Transaction<'_, Postgres>,
    except_id: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE correspondence_signers SET is_default = false, updated_at = now()
         WHERE is_default = true AND deleted_at IS NULL AND ($1::uuid IS NULL OR id <> $1)",
    )
    .bind(except_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(super) async fn list(
    pool: &PgPool,
    include_inactive: bool,
) -> Result<Vec<CorrespondenceSigner>, AppError> {
    let sql = format!(
        "SELECT {SIGNER_COLS} FROM correspondence_signers
         WHERE deleted_at IS NULL AND ($1::bool OR is_active = true)
         ORDER BY is_default DESC, is_active DESC, name ASC, id ASC"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(include_inactive)
        .fetch_all(pool)
        .await?;
    rows.iter()
        .map(map_signer)
        .collect::<Result<Vec<_>, _>>()
        .map_err(AppError::from)
}

pub(super) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<CorrespondenceSigner>, AppError> {
    let sql = format!(
        "SELECT {SIGNER_COLS} FROM correspondence_signers WHERE id = $1 AND deleted_at IS NULL"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.as_ref()
        .map(map_signer)
        .transpose()
        .map_err(AppError::from)
}

pub(super) async fn create(
    pool: &PgPool,
    input: &ValidatedCreateSigner,
) -> Result<CorrespondenceSigner, AppError> {
    let mut tx = pool.begin().await?;
    if input.is_default {
        lock_default_slot(&mut tx).await?;
        clear_other_defaults(&mut tx, None).await?;
    }
    let sql = format!(
        "INSERT INTO correspondence_signers (employee_id, user_id, name, title, nip, is_default, is_active)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {SIGNER_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(input.employee_id)
        .bind(input.user_id)
        .bind(&input.name)
        .bind(&input.title)
        .bind(&input.nip)
        .bind(input.is_default)
        .bind(input.is_active)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(map_signer(&row)?)
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateSignerInput,
) -> Result<CorrespondenceSigner, AppError> {
    let mut tx = pool.begin().await?;
    if input.is_default == Some(true) {
        lock_default_slot(&mut tx).await?;
    }
    let (cur_default, cur_active): (bool, bool) = sqlx::query_as(
        "SELECT is_default, is_active FROM correspondence_signers
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Penandatangan tidak ditemukan"))?;
    let (next_default, next_active) =
        resolve_signer_flags(cur_default, cur_active, input.is_default, input.is_active)?;
    if next_default && !cur_default {
        clear_other_defaults(&mut tx, Some(id)).await?;
    }
    let sql = format!(
        "UPDATE correspondence_signers
         SET employee_id = CASE WHEN $2 THEN $3 ELSE employee_id END,
             user_id = CASE WHEN $4 THEN $5 ELSE user_id END,
             name = COALESCE($6, name), title = COALESCE($7, title),
             nip = CASE WHEN $8 THEN $9 ELSE nip END,
             is_default = $10, is_active = $11, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SIGNER_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(input.employee_id.is_changed())
        .bind(input.employee_id.value())
        .bind(input.user_id.is_changed())
        .bind(input.user_id.value())
        .bind(&input.name)
        .bind(&input.title)
        .bind(input.nip.is_changed())
        .bind(input.nip.value())
        .bind(next_default)
        .bind(next_active)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(map_signer(&row)?)
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(String, String), AppError> {
    sqlx::query_as(
        "UPDATE correspondence_signers
         SET deleted_at = now(), is_active = false, is_default = false, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING name, title",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Penandatangan tidak ditemukan"))
}

pub(super) async fn set_signature_key(
    pool: &PgPool,
    id: Uuid,
    new_key: &str,
) -> Result<(CorrespondenceSigner, Option<String>), AppError> {
    let sql = format!(
        "UPDATE correspondence_signers AS cs SET signature_storage_key = $2, updated_at = now()
         FROM (SELECT id, signature_storage_key AS previous_key FROM correspondence_signers
               WHERE id = $1 AND deleted_at IS NULL FOR UPDATE) AS prev
         WHERE cs.id = prev.id RETURNING {SIGNER_ALIAS_COLS}, prev.previous_key"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(new_key)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::not_found("Penandatangan tidak ditemukan"))?;
    Ok((map_signer(&row)?, row.try_get("previous_key")?))
}

pub(super) async fn is_signature_referenced_by_snapshot(
    pool: &PgPool,
    storage_key: &str,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM outgoing_letters
         WHERE deleted_at IS NULL AND signer_snapshot->>'signatureStorageKey' = $1)",
    )
    .bind(storage_key)
    .fetch_one(pool)
    .await?)
}
