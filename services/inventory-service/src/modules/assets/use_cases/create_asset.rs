use jiff::civil::Date;
use platform_core::error::AppError;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::assets::domain::{
    InventoryAssetDto, format_unit_number, validate_non_negative_i32, validate_non_negative_i64,
    validate_quantity,
};
use crate::modules::assets::repo;
use crate::modules::assets::repo::asset_commands::CreateAssetParams;
use crate::modules::assets::repo::unit_commands::InsertUnitsBatchParams;
use crate::modules::reference_data::domain::{optional_trimmed_len, require_trimmed_len};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAssetInput {
    pub name: String,
    pub quantity: Option<i32>,
    pub category_id: Uuid,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub barcode: Option<String>,
    pub asset_number: Option<String>,
    pub purchase_date: Date,
    pub purchase_price: i64,
    pub useful_life_months: Option<i32>,
    pub funding_source_id: Option<Uuid>,
    pub location_id: Uuid,
    pub status_id: Uuid,
    pub condition_id: Uuid,
    pub notes: Option<String>,
}

struct ValidatedInput {
    name: String,
    quantity: i32,
    category_id: Uuid,
    brand: Option<String>,
    model: Option<String>,
    barcode: Option<String>,
    asset_number: Option<String>,
    purchase_date: Date,
    purchase_price: i64,
    useful_life_months: i32,
    funding_source_id: Option<Uuid>,
    location_id: Uuid,
    status_id: Uuid,
    condition_id: Uuid,
    notes: Option<String>,
}

fn validate_input(input: CreateAssetInput) -> Result<ValidatedInput, AppError> {
    Ok(ValidatedInput {
        name: require_trimmed_len("assetName", &input.name, 150)?,
        quantity: validate_quantity(input.quantity)?,
        category_id: input.category_id,
        brand: optional_trimmed_len("assetBrand", input.brand, Some(100))?,
        model: optional_trimmed_len("assetModel", input.model, Some(100))?,
        barcode: optional_trimmed_len("barcode", input.barcode, Some(100))?,
        asset_number: optional_trimmed_len("assetNumber", input.asset_number, Some(80))?,
        purchase_date: input.purchase_date,
        purchase_price: validate_non_negative_i64("purchasePrice", input.purchase_price)?,
        useful_life_months: validate_non_negative_i32(
            "usefulLife",
            input.useful_life_months.unwrap_or(0),
        )?,
        funding_source_id: input.funding_source_id,
        location_id: input.location_id,
        status_id: input.status_id,
        condition_id: input.condition_id,
        notes: optional_trimmed_len("notes", input.notes, None)?,
    })
}

fn build_unit_batch(
    asset_number: &str,
    quantity: i32,
    custom_barcode: Option<&str>,
) -> (Vec<String>, Vec<String>) {
    let mut unit_numbers = Vec::with_capacity(usize::try_from(quantity).unwrap_or(0));
    let mut barcodes = Vec::with_capacity(usize::try_from(quantity).unwrap_or(0));
    for seq in 1..=quantity {
        let unit_number = format_unit_number(asset_number, seq);
        let barcode = if quantity == 1 {
            custom_barcode.unwrap_or(&unit_number).to_owned()
        } else {
            unit_number.clone()
        };
        unit_numbers.push(unit_number);
        barcodes.push(barcode);
    }
    (unit_numbers, barcodes)
}

async fn validate_create_refs(
    conn: &mut sqlx::PgConnection,
    data: &ValidatedInput,
) -> Result<String, AppError> {
    let category_code = repo::fetch_category_code(&mut *conn, data.category_id).await?;
    repo::ensure_condition_exists(&mut *conn, data.condition_id).await?;
    repo::ensure_assignable_unit_status(&mut *conn, data.status_id).await?;
    repo::ensure_location_exists(&mut *conn, data.location_id).await?;
    if let Some(fs_id) = data.funding_source_id {
        repo::ensure_funding_source_exists(&mut *conn, fs_id).await?;
    }
    Ok(category_code)
}

async fn resolve_asset_number(
    conn: &mut sqlx::PgConnection,
    explicit: Option<String>,
    category_code: &str,
    year: i32,
) -> Result<String, AppError> {
    match explicit {
        Some(number) => Ok(number),
        None => repo::asset_commands::allocate_asset_number(conn, category_code, year).await,
    }
}

async fn insert_in_tx(
    tx: &mut sqlx::PgConnection,
    data: ValidatedInput,
) -> Result<InventoryAssetDto, AppError> {
    let category_code = validate_create_refs(tx, &data).await?;
    let asset_number = resolve_asset_number(
        tx,
        data.asset_number,
        &category_code,
        i32::from(data.purchase_date.year()),
    )
    .await?;
    let (unit_numbers, barcodes) =
        build_unit_batch(&asset_number, data.quantity, data.barcode.as_deref());
    let params = CreateAssetParams {
        asset_number,
        name: data.name,
        category_id: data.category_id,
        brand: data.brand,
        model: data.model,
        purchase_date: data.purchase_date,
        purchase_price: data.purchase_price,
        useful_life_months: data.useful_life_months,
        funding_source_id: data.funding_source_id,
        notes: data.notes,
        next_unit_seq: data.quantity,
    };
    let asset_id = repo::asset_commands::insert_asset(tx, &params).await?;
    let unit_params = InsertUnitsBatchParams {
        asset_id,
        purchase_price: data.purchase_price,
        condition_id: data.condition_id,
        status_id: data.status_id,
        location_id: data.location_id,
        unit_numbers: &unit_numbers,
        barcodes: &barcodes,
    };
    repo::unit_commands::insert_units_batch(tx, &unit_params).await?;
    repo::asset_queries::get_asset(tx, asset_id)
        .await?
        .ok_or_else(|| AppError::internal("created asset missing after insert"))
}

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    input: CreateAssetInput,
) -> Result<InventoryAssetDto, AppError> {
    let data = validate_input(input)?;
    let mut tx = pool.begin().await?;
    let dto = insert_in_tx(&mut tx, data).await?;
    tx.commit().await?;
    Ok(dto)
}
