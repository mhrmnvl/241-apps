use platform_core::error::AppError;
use platform_core::patch::PatchField;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::map_pg_delete_err;
use crate::modules::reference_data::domain::{InventoryStatusDto, InventoryStatusKey};

#[derive(FromRow)]
struct StatusRow {
    id: Uuid,
    code: String,
    name: String,
    allow_transactions: bool,
    system_key: Option<String>,
    created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<StatusRow> for InventoryStatusDto {
    type Error = AppError;

    fn try_from(row: StatusRow) -> Result<Self, Self::Error> {
        let system_key = row
            .system_key
            .as_deref()
            .map(InventoryStatusKey::from_db)
            .transpose()?;
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            allow_transactions: row.allow_transactions,
            system_key,
            created_at: row.created_at.to_jiff(),
        })
    }
}

pub(in crate::modules::reference_data) async fn list<'e, E: PgExecutor<'e>>(
    executor: E,
    search: Option<&str>,
) -> Result<Vec<InventoryStatusDto>, AppError> {
    let pattern = contains_pattern(search);
    let rows: Vec<StatusRow> = sqlx::query_as(
        "SELECT id, code, name, allow_transactions, system_key, created_at
         FROM inventory_statuses
         WHERE ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(pattern)
    .fetch_all(executor)
    .await?;
    rows.into_iter().map(InventoryStatusDto::try_from).collect()
}

pub(in crate::modules::reference_data) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
    allow_transactions: bool,
    system_key: Option<InventoryStatusKey>,
) -> Result<InventoryStatusDto, AppError> {
    let row: StatusRow = sqlx::query_as(
        "INSERT INTO inventory_statuses (code, name, allow_transactions, system_key)
         VALUES ($1, $2, $3, $4)
         RETURNING id, code, name, allow_transactions, system_key, created_at",
    )
    .bind(code)
    .bind(name)
    .bind(allow_transactions)
    .bind(system_key.map(InventoryStatusKey::as_db))
    .fetch_one(pool)
    .await?;
    InventoryStatusDto::try_from(row)
}

fn guard_system_status_update(
    existing_key: InventoryStatusKey,
    allow_transactions: Option<bool>,
    system_key: &PatchField<InventoryStatusKey>,
) -> Result<(), AppError> {
    let mutating_key = match system_key {
        PatchField::Unchanged => false,
        PatchField::Clear => true,
        PatchField::Set(new_key) => *new_key != existing_key,
    };
    if mutating_key {
        return Err(AppError::bad_request_code(
            "PROTECTED_SYSTEM_STATUS",
            "Kunci sistem status bawaan tidak dapat diubah atau dihapus",
        ));
    }
    if existing_key != InventoryStatusKey::Available && allow_transactions == Some(true) {
        return Err(AppError::bad_request_code(
            "PROTECTED_SYSTEM_STATUS",
            "Status sistem peminjaman tidak boleh mengizinkan transaksi",
        ));
    }
    Ok(())
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    code: Option<&str>,
    name: Option<&str>,
    allow_transactions: Option<bool>,
    system_key: &PatchField<InventoryStatusKey>,
) -> Result<InventoryStatusDto, AppError> {
    let mut tx = pool.begin().await?;
    let existing: Option<(Option<String>, bool)> = sqlx::query_as(
        "SELECT system_key, allow_transactions FROM inventory_statuses WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((existing_key_raw, _)) = existing else {
        return Err(AppError::not_found("Status inventaris tidak ditemukan"));
    };
    if let Some(raw_key) = existing_key_raw.as_deref() {
        let existing_key = InventoryStatusKey::from_db(raw_key)?;
        guard_system_status_update(existing_key, allow_transactions, system_key)?;
    }
    let row: StatusRow = sqlx::query_as(
        "UPDATE inventory_statuses
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             allow_transactions = COALESCE($4, allow_transactions),
             system_key = CASE WHEN $5 THEN $6 ELSE system_key END
         WHERE id = $1
         RETURNING id, code, name, allow_transactions, system_key, created_at",
    )
    .bind(id)
    .bind(code)
    .bind(name)
    .bind(allow_transactions)
    .bind(system_key.is_changed())
    .bind(system_key.value().copied().map(InventoryStatusKey::as_db))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    InventoryStatusDto::try_from(row)
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let existing: Option<(Option<String>,)> =
        sqlx::query_as("SELECT system_key FROM inventory_statuses WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((system_key,)) = existing else {
        return Err(AppError::not_found("Status inventaris tidak ditemukan"));
    };
    if system_key.is_some() {
        return Err(AppError::bad_request_code(
            "PROTECTED_SYSTEM_STATUS",
            "Status sistem bawaan tidak dapat dihapus",
        ));
    }
    let affected =
        sqlx::query("DELETE FROM inventory_statuses WHERE id = $1 AND system_key IS NULL")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_pg_delete_err)?
            .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Status inventaris tidak ditemukan"));
    }
    tx.commit().await?;
    Ok(())
}
