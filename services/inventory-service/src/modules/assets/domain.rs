use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::reference_data::domain::InventoryStatusKey;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryRefSummaryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssetUnitAssetRefDto {
    pub id: Uuid,
    pub asset_number: String,
    pub name: String,
    pub category: Option<InventoryRefSummaryDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryAssetCountDto {
    pub units: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryAssetUnitDto {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub barcode: Option<String>,
    pub current_book_value: i64,
    pub condition_id: Uuid,
    pub status_id: Uuid,
    pub location_id: Uuid,
    pub custodian_id: Option<Uuid>,
    pub notes: Option<String>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<AssetUnitAssetRefDto>,
    pub condition: Option<InventoryRefSummaryDto>,
    pub status: Option<InventoryRefSummaryDto>,
    pub location: Option<InventoryRefSummaryDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryAssetDto {
    pub id: Uuid,
    pub asset_number: String,
    pub name: String,
    pub category_id: Uuid,
    pub funding_source_id: Option<Uuid>,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub purchase_date: NaiveDate,
    pub purchase_price: i64,
    pub useful_life_months: i32,
    pub notes: Option<String>,
    pub image_url: Option<String>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub category: Option<InventoryRefSummaryDto>,
    pub funding_source: Option<InventoryRefSummaryDto>,
    pub units: Vec<InventoryAssetUnitDto>,
    #[serde(rename = "_count")]
    pub count: InventoryAssetCountDto,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct AssetListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub keyword: Option<String>,
    pub category_id: Option<String>,
    pub location_id: Option<String>,
    pub status_id: Option<String>,
    pub condition_id: Option<String>,
    pub funding_source_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct AssetUnitListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub lendable: Option<bool>,
    pub search: Option<String>,
}

pub fn format_asset_prefix(category_code: &str, year: i32) -> String {
    format!("AST-{}/{year}", category_code.trim().to_uppercase())
}

pub fn format_asset_number(prefix: &str, seq: i32) -> String {
    format!("{prefix}/{seq:03}")
}

pub fn format_unit_number(asset_number: &str, seq: i32) -> String {
    format!("{asset_number}-{seq:02}")
}

pub fn validate_quantity(qty: Option<i32>) -> Result<i32, AppError> {
    let val = qty.unwrap_or(1);
    if !(1..=500).contains(&val) {
        return Err(AppError::bad_request(
            "Jumlah unit harus berada di antara 1 dan 500",
        ));
    }
    Ok(val)
}

pub fn validate_non_negative_i64(field: &str, value: i64) -> Result<i64, AppError> {
    if value < 0 {
        return Err(AppError::bad_request(format!(
            "{field} tidak boleh bernilai negatif"
        )));
    }
    Ok(value)
}

pub fn validate_non_negative_i32(field: &str, value: i32) -> Result<i32, AppError> {
    if value < 0 {
        return Err(AppError::bad_request(format!(
            "{field} tidak boleh bernilai negatif"
        )));
    }
    Ok(value)
}

pub fn is_loan_managed_status_key(key: Option<InventoryStatusKey>) -> bool {
    matches!(
        key,
        Some(
            InventoryStatusKey::LoanPending
                | InventoryStatusKey::LoanApproved
                | InventoryStatusKey::Loaned
                | InventoryStatusKey::LoanReturned
                | InventoryStatusKey::LoanRejected
        )
    )
}

pub fn is_locked_unit_status_key(key: Option<InventoryStatusKey>) -> bool {
    matches!(
        key,
        Some(InventoryStatusKey::LoanPending | InventoryStatusKey::Loaned)
    )
}

pub fn parse_optional_uuid_filter(raw: Option<&str>) -> Result<Option<Uuid>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return Ok(None);
    }
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request("Parameter filter UUID tidak valid"))
}

#[cfg(test)]
mod tests {
    use super::{
        format_asset_number, format_asset_prefix, format_unit_number, is_loan_managed_status_key,
        is_locked_unit_status_key, parse_optional_uuid_filter, validate_quantity,
    };
    use crate::modules::reference_data::domain::InventoryStatusKey;
    use platform_core::error::AppError;
    use uuid::Uuid;

    #[test]
    fn asset_and_unit_number_formatting() {
        let prefix = format_asset_prefix(" electronics ", 2026);
        assert_eq!(prefix, "AST-ELECTRONICS/2026");
        let asset_no = format_asset_number(&prefix, 1);
        assert_eq!(asset_no, "AST-ELECTRONICS/2026/001");
        assert_eq!(
            format_unit_number(&asset_no, 1),
            "AST-ELECTRONICS/2026/001-01"
        );
        assert_eq!(validate_quantity(None).ok(), Some(1));
        assert_eq!(validate_quantity(Some(500)).ok(), Some(500));
        assert!(matches!(
            validate_quantity(Some(0)),
            Err(AppError::BadRequest { .. })
        ));
        assert!(matches!(
            validate_quantity(Some(501)),
            Err(AppError::BadRequest { .. })
        ));
    }

    #[test]
    fn loan_managed_status_key_allows_only_available_and_none() {
        assert!(!is_loan_managed_status_key(None));
        assert!(!is_loan_managed_status_key(Some(
            InventoryStatusKey::Available
        )));
        for locked in [
            InventoryStatusKey::LoanPending,
            InventoryStatusKey::LoanApproved,
            InventoryStatusKey::Loaned,
            InventoryStatusKey::LoanReturned,
            InventoryStatusKey::LoanRejected,
        ] {
            assert!(
                is_loan_managed_status_key(Some(locked)),
                "expected {locked:?} to be loan-managed"
            );
        }
        assert!(is_locked_unit_status_key(Some(
            InventoryStatusKey::LoanPending
        )));
        assert!(is_locked_unit_status_key(Some(InventoryStatusKey::Loaned)));
        assert!(!is_locked_unit_status_key(Some(
            InventoryStatusKey::Available
        )));
    }

    #[test]
    fn optional_uuid_filter_treats_all_as_none_and_rejects_garbage() {
        assert_eq!(parse_optional_uuid_filter(None).ok(), Some(None));
        assert_eq!(parse_optional_uuid_filter(Some("")).ok(), Some(None));
        assert_eq!(parse_optional_uuid_filter(Some("   ")).ok(), Some(None));
        assert_eq!(parse_optional_uuid_filter(Some("all")).ok(), Some(None));
        assert_eq!(parse_optional_uuid_filter(Some(" ALL ")).ok(), Some(None));
        let id = Uuid::new_v4();
        let id_str = id.to_string();
        assert_eq!(
            parse_optional_uuid_filter(Some(&id_str)).ok(),
            Some(Some(id))
        );
        assert!(matches!(
            parse_optional_uuid_filter(Some("not-a-uuid")),
            Err(AppError::BadRequest { .. })
        ));
    }
}
