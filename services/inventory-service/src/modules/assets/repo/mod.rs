pub(super) mod asset_commands;
pub(super) mod asset_queries;
pub(super) mod unit_commands;
pub(super) mod unit_queries;

use platform_core::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::modules::assets::domain::is_loan_managed_status_key;
use crate::modules::reference_data::domain::InventoryStatusKey;

pub(super) async fn fetch_category_code(
    conn: &mut PgConnection,
    category_id: Uuid,
) -> Result<String, AppError> {
    let code: Option<String> =
        sqlx::query_scalar("SELECT code FROM inventory_categories WHERE id = $1")
            .bind(category_id)
            .fetch_optional(conn)
            .await?;
    code.ok_or_else(|| {
        AppError::bad_request_code("INVALID_REFERENCE", "Kategori inventaris tidak ditemukan")
    })
}

pub(super) async fn ensure_condition_exists(
    conn: &mut PgConnection,
    condition_id: Uuid,
) -> Result<(), AppError> {
    let found: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM inventory_conditions WHERE id = $1)")
            .bind(condition_id)
            .fetch_one(conn)
            .await?;
    if !found {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Kondisi inventaris tidak ditemukan",
        ));
    }
    Ok(())
}

pub(super) async fn ensure_location_exists(
    conn: &mut PgConnection,
    location_id: Uuid,
) -> Result<(), AppError> {
    let found: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM inventory_locations WHERE id = $1)")
            .bind(location_id)
            .fetch_one(conn)
            .await?;
    if !found {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Lokasi inventaris tidak ditemukan",
        ));
    }
    Ok(())
}

pub(super) async fn ensure_funding_source_exists(
    conn: &mut PgConnection,
    funding_source_id: Uuid,
) -> Result<(), AppError> {
    let found: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM inventory_funding_sources WHERE id = $1)")
            .bind(funding_source_id)
            .fetch_one(conn)
            .await?;
    if !found {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Sumber dana inventaris tidak ditemukan",
        ));
    }
    Ok(())
}

pub(super) async fn ensure_assignable_unit_status(
    conn: &mut PgConnection,
    status_id: Uuid,
) -> Result<(), AppError> {
    let row: Option<(Option<String>,)> =
        sqlx::query_as("SELECT system_key FROM inventory_statuses WHERE id = $1")
            .bind(status_id)
            .fetch_optional(conn)
            .await?;
    let Some((raw_key,)) = row else {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Status inventaris tidak ditemukan",
        ));
    };
    let parsed_key = raw_key
        .as_deref()
        .map(InventoryStatusKey::from_db)
        .transpose()?;
    if is_loan_managed_status_key(parsed_key) {
        return Err(AppError::bad_request_code(
            "INVALID_UNIT_STATUS",
            "Status pinjaman tidak dapat dipilih secara manual",
        ));
    }
    Ok(())
}
