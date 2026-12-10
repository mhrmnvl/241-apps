use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    InventoryConditionDto, InventoryLocationDto, InventoryStatusDto,
};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CirculationUnitAssetDto {
    pub id: Uuid,
    pub asset_number: String,
    pub name: String,
    pub category_id: Uuid,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub purchase_date: NaiveDate,
    pub purchase_price: i64,
    pub useful_life_months: i32,
    pub funding_source_id: Option<Uuid>,
    pub image_url: Option<String>,
    pub notes: Option<String>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CirculationUnitDto {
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
    pub asset: Option<CirculationUnitAssetDto>,
    pub location: Option<InventoryLocationDto>,
    pub status: Option<InventoryStatusDto>,
    pub condition: Option<InventoryConditionDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryLoanItemDto {
    pub id: Uuid,
    pub loan_id: Uuid,
    pub unit_id: Uuid,
    pub returned_condition_id: Option<Uuid>,
    pub notes: Option<String>,
    pub unit: Option<CirculationUnitDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryLoanDto {
    pub id: Uuid,
    pub loan_number: String,
    pub requester_id: Uuid,
    pub expected_return_date: NaiveDate,
    pub actual_return_date: Option<NaiveDate>,
    pub purpose: String,
    pub status_id: Uuid,
    pub workflow_instance_id: Option<Uuid>,
    pub status: Option<InventoryStatusDto>,
    pub items: Vec<InventoryLoanItemDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryTransactionTypeDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub direction: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryHistoryDto {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub transaction_type_id: Uuid,
    pub previous_condition_id: Option<Uuid>,
    pub new_condition_id: Option<Uuid>,
    pub previous_status_id: Option<Uuid>,
    pub new_status_id: Option<Uuid>,
    pub previous_location_id: Option<Uuid>,
    pub new_location_id: Option<Uuid>,
    pub previous_custodian_id: Option<Uuid>,
    pub new_custodian_id: Option<Uuid>,
    pub note: Option<String>,
    pub changed_by_id: Uuid,
    pub changed_at: DateTime<Utc>,
    pub transaction_type: InventoryTransactionTypeDto,
    pub unit: Option<CirculationUnitDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLoanItemInput {
    pub unit_id: Uuid,
    pub returned_condition_id: Uuid,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct LoanListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub keyword: Option<String>,
    pub status_id: Option<String>,
    pub requester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct HistoryListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub unit_id: Option<Uuid>,
}

pub fn format_loan_number(jakarta_day: NaiveDate, seq: i32) -> String {
    format!("LN-{}-{seq:04}", jakarta_day.format("%Y%m%d"))
}

pub fn validate_unique_unit_ids(ids: &[Uuid]) -> Result<(), AppError> {
    if ids.is_empty() {
        return Err(AppError::bad_request(
            "Minimal satu unit aset harus dipilih untuk dipinjam",
        ));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    for id in ids {
        if !seen.insert(*id) {
            return Err(AppError::bad_request(
                "Daftar unit aset tidak boleh mengandung duplikat",
            ));
        }
    }
    Ok(())
}

pub fn validate_return_item_coverage(
    expected: &[Uuid],
    provided: &[ReturnLoanItemInput],
) -> Result<(), AppError> {
    if provided.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_RETURN_ITEMS",
            "Daftar unit pengembalian wajib diisi",
        ));
    }
    let mut provided_set = HashSet::with_capacity(provided.len());
    for item in provided {
        if !provided_set.insert(item.unit_id) {
            return Err(AppError::bad_request_code(
                "INVALID_RETURN_ITEMS",
                "Daftar unit pengembalian tidak boleh mengandung duplikat",
            ));
        }
    }
    let expected_set: HashSet<Uuid> = expected.iter().copied().collect();
    if provided_set != expected_set {
        return Err(AppError::bad_request_code(
            "INVALID_RETURN_ITEMS",
            "Daftar unit pengembalian harus mencakup seluruh unit pada pinjaman",
        ));
    }
    Ok(())
}

pub fn parse_optional_status_id(raw: Option<&str>) -> Result<Option<Uuid>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return Ok(None);
    }
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request("Parameter filter statusId tidak valid"))
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use chrono_tz::Asia::Jakarta;
    use platform_core::error::AppError;
    use platform_core::time::jakarta_date;
    use uuid::Uuid;

    use super::{
        ReturnLoanItemInput, format_loan_number, parse_optional_status_id,
        validate_return_item_coverage, validate_unique_unit_ids,
    };

    #[test]
    fn loan_number_uses_jakarta_calendar_date_across_utc_midnight()
    -> Result<(), Box<dyn std::error::Error>> {
        let instant = DateTime::parse_from_rfc3339("2026-12-08T17:30:00Z")?.with_timezone(&Utc);
        let jakarta_day = jakarta_date(instant, Jakarta);
        assert_eq!(jakarta_day.to_string(), "2026-12-09");
        assert_eq!(format_loan_number(jakarta_day, 1), "LN-20261209-0001");
        assert_eq!(format_loan_number(jakarta_day, 42), "LN-20261209-0042");
        Ok(())
    }

    #[test]
    fn unique_unit_ids_and_return_coverage_reject_empty_duplicates_missing_and_extra() {
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let u3 = Uuid::new_v4();
        let cond = Uuid::new_v4();

        assert!(matches!(
            validate_unique_unit_ids(&[]),
            Err(AppError::BadRequest { .. })
        ));
        assert!(matches!(
            validate_unique_unit_ids(&[u1, u1]),
            Err(AppError::BadRequest { .. })
        ));
        assert!(validate_unique_unit_ids(&[u1, u2]).is_ok());

        let mk = |unit_id: Uuid| ReturnLoanItemInput {
            unit_id,
            returned_condition_id: cond,
            notes: None,
        };

        for bad in [
            vec![],
            vec![mk(u1), mk(u1)],
            vec![mk(u1)],
            vec![mk(u1), mk(u2), mk(u3)],
            vec![mk(u1), mk(u3)],
        ] {
            let err = validate_return_item_coverage(&[u1, u2], &bad);
            assert!(
                matches!(
                    err,
                    Err(AppError::BadRequest {
                        code: Some(ref c),
                        ..
                    }) if c == "INVALID_RETURN_ITEMS"
                ),
                "expected INVALID_RETURN_ITEMS"
            );
        }

        assert!(validate_return_item_coverage(&[u1, u2], &[mk(u2), mk(u1)]).is_ok());
    }

    #[test]
    fn parse_optional_status_id_handles_all_and_invalid_values() {
        let id = Uuid::new_v4();
        let id_str = id.to_string();
        assert_eq!(parse_optional_status_id(None).ok(), Some(None));
        assert_eq!(parse_optional_status_id(Some("all")).ok(), Some(None));
        assert_eq!(parse_optional_status_id(Some(" ALL ")).ok(), Some(None));
        assert_eq!(parse_optional_status_id(Some(&id_str)).ok(), Some(Some(id)));
        assert!(matches!(
            parse_optional_status_id(Some("bad")),
            Err(AppError::BadRequest { .. })
        ));
    }
}
