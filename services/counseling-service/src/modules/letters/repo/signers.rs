use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::letters::domain::{CreateSignerInput, SignerRoleSlot};
use crate::modules::letters::repo::LetterSignerRecord;

pub(super) const SIGNER_COLS: &str = "
    id, employee_id, user_id, name, title, nip, role_slot::text AS role_slot,
    signature_attachment_id, is_default, is_active, created_at, updated_at
";

pub(super) async fn clear_default_for_slot(
    tx: &mut Transaction<'_, Postgres>,
    role_slot: SignerRoleSlot,
    except_id: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE counseling_signers
         SET is_default = FALSE, updated_at = now()
         WHERE role_slot = $1::text
           AND is_default = TRUE
           AND deleted_at IS NULL
           AND ($2::uuid IS NULL OR id <> $2)",
    )
    .bind(role_slot)
    .bind(except_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::letters) async fn list_signers(
    pool: &PgPool,
    is_active: Option<bool>,
) -> Result<Vec<LetterSignerRecord>, AppError> {
    let sql = format!(
        "SELECT {SIGNER_COLS}
         FROM counseling_signers
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
         ORDER BY is_default DESC, role_slot ASC, name ASC, id ASC"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(is_active)
        .fetch_all(pool)
        .await?)
}

pub(in crate::modules::letters) async fn list_employee_ids(
    pool: &PgPool,
) -> Result<Vec<Uuid>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT DISTINCT employee_id FROM counseling_signers
         WHERE employee_id IS NOT NULL AND deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?)
}

pub(in crate::modules::letters) async fn find_active_signer_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<LetterSignerRecord, AppError> {
    let sql = format!(
        "SELECT {SIGNER_COLS}
         FROM counseling_signers
         WHERE id = $1 AND deleted_at IS NULL"
    );
    let row: Option<LetterSignerRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.ok_or_else(|| AppError::not_found("SIGNER_NOT_FOUND"))
}

pub(in crate::modules::letters) async fn find_default_signer_by_slot(
    pool: &PgPool,
    role_slot: SignerRoleSlot,
) -> Result<Option<LetterSignerRecord>, AppError> {
    let sql = format!(
        "SELECT {SIGNER_COLS}
         FROM counseling_signers
         WHERE role_slot = $1::text
           AND is_default = TRUE
           AND is_active = TRUE
           AND deleted_at IS NULL
         LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(role_slot)
        .fetch_optional(pool)
        .await?)
}

pub(in crate::modules::letters) async fn create_signer(
    pool: &PgPool,
    input: &CreateSignerInput,
) -> Result<LetterSignerRecord, AppError> {
    let is_default = input.is_default.unwrap_or(false);
    let is_active = input.is_active.unwrap_or(true);
    let mut tx = pool.begin().await?;
    if is_default {
        clear_default_for_slot(&mut tx, input.role_slot, None).await?;
    }
    let sql = format!(
        "INSERT INTO counseling_signers
            (employee_id, user_id, name, title, nip, role_slot, is_default, is_active)
         VALUES ($1, $2, $3, $4, $5, $6::text, $7, $8)
         RETURNING {SIGNER_COLS}"
    );
    let row: LetterSignerRecord = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.employee_id)
        .bind(input.user_id)
        .bind(&input.name)
        .bind(&input.title)
        .bind(&input.nip)
        .bind(input.role_slot)
        .bind(is_default)
        .bind(is_active)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row)
}
