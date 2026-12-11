use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::modules::assets::domain::{format_asset_number, format_asset_prefix};

pub(in crate::modules::assets) struct CreateAssetParams {
    pub asset_number: String,
    pub name: String,
    pub category_id: Uuid,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub purchase_date: Date,
    pub purchase_price: i64,
    pub useful_life_months: i32,
    pub funding_source_id: Option<Uuid>,
    pub notes: Option<String>,
    pub next_unit_seq: i32,
}

pub(in crate::modules::assets) struct UpdateAssetParams {
    pub name: Option<String>,
    pub category_id: Option<Uuid>,
    pub asset_number: Option<String>,
    pub brand: PatchField<String>,
    pub model: PatchField<String>,
    pub purchase_date: Option<Date>,
    pub purchase_price: Option<i64>,
    pub useful_life_months: Option<i32>,
    pub funding_source_id: PatchField<Uuid>,
    pub image_url: PatchField<String>,
    pub notes: PatchField<String>,
}

pub(in crate::modules::assets) async fn allocate_asset_number(
    conn: &mut PgConnection,
    category_code: &str,
    year: i32,
) -> Result<String, AppError> {
    let prefix = format_asset_prefix(category_code, year);
    loop {
        let seq: i32 = sqlx::query_scalar(
            "INSERT INTO inventory_asset_counters (prefix, last_seq)
             VALUES ($1, 1)
             ON CONFLICT (prefix) DO UPDATE
             SET last_seq = inventory_asset_counters.last_seq + 1
             RETURNING last_seq",
        )
        .bind(&prefix)
        .fetch_one(&mut *conn)
        .await?;
        let candidate = format_asset_number(&prefix, seq);
        let taken: bool = sqlx::query_scalar(
            "SELECT EXISTS(
                SELECT 1 FROM inventory_assets
                WHERE asset_number = $1 AND deleted_at IS NULL
            )",
        )
        .bind(&candidate)
        .fetch_one(&mut *conn)
        .await?;
        if !taken {
            return Ok(candidate);
        }
    }
}

pub(in crate::modules::assets) async fn insert_asset(
    conn: &mut PgConnection,
    params: &CreateAssetParams,
) -> Result<Uuid, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_assets (
             asset_number, name, category_id, brand, model,
             purchase_date, purchase_price, useful_life_months,
             funding_source_id, notes, next_unit_seq
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING id",
    )
    .bind(&params.asset_number)
    .bind(&params.name)
    .bind(params.category_id)
    .bind(params.brand.as_deref())
    .bind(params.model.as_deref())
    .bind(params.purchase_date.to_sqlx())
    .bind(params.purchase_price)
    .bind(params.useful_life_months)
    .bind(params.funding_source_id)
    .bind(params.notes.as_deref())
    .bind(params.next_unit_seq)
    .fetch_one(conn)
    .await?;
    Ok(id)
}

pub(in crate::modules::assets) async fn update_asset(
    conn: &mut PgConnection,
    id: Uuid,
    params: &UpdateAssetParams,
) -> Result<bool, AppError> {
    let affected = sqlx::query(
        "UPDATE inventory_assets
         SET name = COALESCE($2, name),
             category_id = COALESCE($3, category_id),
             asset_number = COALESCE($4, asset_number),
             brand = CASE WHEN $5 THEN $6 ELSE brand END,
             model = CASE WHEN $7 THEN $8 ELSE model END,
             purchase_date = COALESCE($9, purchase_date),
             purchase_price = COALESCE($10, purchase_price),
             useful_life_months = COALESCE($11, useful_life_months),
             funding_source_id = CASE WHEN $12 THEN $13 ELSE funding_source_id END,
             image_url = CASE WHEN $14 THEN $15 ELSE image_url END,
             notes = CASE WHEN $16 THEN $17 ELSE notes END,
             version = version + 1,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(params.name.as_deref())
    .bind(params.category_id)
    .bind(params.asset_number.as_deref())
    .bind(params.brand.is_changed())
    .bind(params.brand.value().map(String::as_str))
    .bind(params.model.is_changed())
    .bind(params.model.value().map(String::as_str))
    .bind(params.purchase_date.map(ToSqlx::to_sqlx))
    .bind(params.purchase_price)
    .bind(params.useful_life_months)
    .bind(params.funding_source_id.is_changed())
    .bind(params.funding_source_id.value().copied())
    .bind(params.image_url.is_changed())
    .bind(params.image_url.value().map(String::as_str))
    .bind(params.notes.is_changed())
    .bind(params.notes.value().map(String::as_str))
    .execute(conn)
    .await?
    .rows_affected();
    Ok(affected > 0)
}

pub(in crate::modules::assets) async fn lock_active_asset_exists(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<bool, AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM inventory_assets WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(found.is_some())
}

pub(in crate::modules::assets) async fn soft_delete_asset_and_units(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE inventory_assets
         SET deleted_at = now(), version = version + 1, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE inventory_asset_units
         SET deleted_at = now(), version = version + 1, updated_at = now()
         WHERE asset_id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
