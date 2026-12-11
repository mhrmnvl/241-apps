use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{DeviceDto, ListDevicesFilter};
use crate::shared::sql::escape_ilike;

const DEVICE_COLUMNS: &str =
    "id, name, location, is_active, last_seen_at, token_issued_at, created_at, updated_at";

const LIST_WHERE: &str = "
    WHERE deleted_at IS NULL
      AND ($1::bool IS NULL OR is_active = $1)
      AND ($2::text IS NULL OR name ILIKE $2 ESCAPE '\\')
";

#[derive(FromRow)]
struct DeviceRow {
    id: Uuid,
    name: String,
    location: Option<String>,
    is_active: bool,
    last_seen_at: Option<jiff_sqlx::Timestamp>,
    token_issued_at: jiff_sqlx::Timestamp,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<DeviceRow> for DeviceDto {
    fn from(row: DeviceRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            location: row.location,
            is_active: row.is_active,
            last_seen_at: row.last_seen_at.map(jiff_sqlx::Timestamp::to_jiff),
            token_issued_at: row.token_issued_at.to_jiff(),
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

fn ilike_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|val| !val.is_empty())
        .map(|val| format!("%{}%", escape_ilike(val)))
}

pub(super) async fn list_paged(
    pool: &PgPool,
    filter: &ListDevicesFilter,
    page: NormalizedPagination,
) -> Result<(Vec<DeviceDto>, i64), AppError> {
    let pattern = ilike_pattern(filter.search.as_deref());
    let count_sql = format!("SELECT COUNT(*) FROM presence_devices {LIST_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.is_active)
        .bind(&pattern)
        .fetch_one(pool)
        .await?;

    let list_sql = format!(
        "SELECT {DEVICE_COLUMNS} FROM presence_devices {LIST_WHERE} \
         ORDER BY name ASC, id ASC LIMIT $3 OFFSET $4"
    );
    let rows: Vec<DeviceRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.is_active)
        .bind(&pattern)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows.into_iter().map(DeviceDto::from).collect(), total))
}

pub(super) async fn insert(
    pool: &PgPool,
    name: &str,
    location: Option<&str>,
    token_hash: &str,
) -> Result<DeviceDto, AppError> {
    let sql = format!(
        "INSERT INTO presence_devices (name, location, token_hash) \
         VALUES ($1, $2, $3) \
         RETURNING {DEVICE_COLUMNS}"
    );
    let row: DeviceRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(name)
        .bind(location)
        .bind(token_hash)
        .fetch_one(pool)
        .await?;
    Ok(DeviceDto::from(row))
}

pub(super) async fn rotate_token(
    pool: &PgPool,
    id: Uuid,
    token_hash: &str,
) -> Result<DeviceDto, AppError> {
    let sql = format!(
        "UPDATE presence_devices \
         SET token_hash = $2, token_issued_at = now(), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {DEVICE_COLUMNS}"
    );
    let row: Option<DeviceRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(token_hash)
        .fetch_optional(pool)
        .await?;
    row.map(DeviceDto::from)
        .ok_or_else(|| AppError::not_found("Perangkat tidak ditemukan"))
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    location: PatchField<String>,
    is_active: Option<bool>,
) -> Result<DeviceDto, AppError> {
    let (set_location, location_val) = match location {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(val) => (true, Some(val)),
    };
    let sql = format!(
        "UPDATE presence_devices \
         SET name = COALESCE($2, name), \
             location = CASE WHEN $3::bool THEN $4 ELSE location END, \
             is_active = COALESCE($5, is_active), \
             updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {DEVICE_COLUMNS}"
    );
    let row: Option<DeviceRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(name)
        .bind(set_location)
        .bind(location_val)
        .bind(is_active)
        .fetch_optional(pool)
        .await?;
    row.map(DeviceDto::from)
        .ok_or_else(|| AppError::not_found("Perangkat tidak ditemukan"))
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<DeviceDto, AppError> {
    let sql = format!(
        "UPDATE presence_devices \
         SET deleted_at = now(), is_active = false, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {DEVICE_COLUMNS}"
    );
    let row: Option<DeviceRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(DeviceDto::from)
        .ok_or_else(|| AppError::not_found("Perangkat tidak ditemukan"))
}

pub(super) async fn touch_last_seen(
    pool: &PgPool,
    device_id: Uuid,
    at: Timestamp,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE presence_devices \
         SET last_seen_at = $2, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(device_id)
    .bind(jiff_sqlx::Timestamp::from(at))
    .execute(pool)
    .await?;
    Ok(())
}
