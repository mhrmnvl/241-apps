use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::patch::PatchField;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum InventoryStatusKey {
    Available,
    LoanPending,
    LoanApproved,
    Loaned,
    LoanReturned,
    LoanRejected,
    LoanCancelled,
}

impl InventoryStatusKey {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Available => "AVAILABLE",
            Self::LoanPending => "LOAN_PENDING",
            Self::LoanApproved => "LOAN_APPROVED",
            Self::Loaned => "LOANED",
            Self::LoanReturned => "LOAN_RETURNED",
            Self::LoanRejected => "LOAN_REJECTED",
            Self::LoanCancelled => "LOAN_CANCELLED",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "AVAILABLE" => Ok(Self::Available),
            "LOAN_PENDING" => Ok(Self::LoanPending),
            "LOAN_APPROVED" => Ok(Self::LoanApproved),
            "LOANED" => Ok(Self::Loaned),
            "LOAN_RETURNED" => Ok(Self::LoanReturned),
            "LOAN_REJECTED" => Ok(Self::LoanRejected),
            "LOAN_CANCELLED" => Ok(Self::LoanCancelled),
            _ => Err(AppError::internal(format!("invalid status key: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchQuery {
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryCategoryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub depreciation_rate_percent: f64,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryLocationDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub room: Option<String>,
    pub rack: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryConditionDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_usable: bool,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryStatusDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub allow_transactions: bool,
    pub system_key: Option<InventoryStatusKey>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryFundingSourceDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryMetadataDto {
    pub categories: Vec<InventoryCategoryDto>,
    pub locations: Vec<InventoryLocationDto>,
    pub conditions: Vec<InventoryConditionDto>,
    pub statuses: Vec<InventoryStatusDto>,
    pub funding_sources: Vec<InventoryFundingSourceDto>,
}

pub(crate) fn default_true() -> bool {
    true
}

pub(crate) fn parse_optional_uuid_filter(
    field: &str,
    raw: Option<&str>,
) -> Result<Option<Uuid>, AppError> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("all"))
    else {
        return Ok(None);
    };
    Uuid::parse_str(value)
        .map(Some)
        .map_err(|_| AppError::bad_request("INVALID_FILTER").with("field", field))
}

pub(crate) fn percent_to_bps(percent: f64) -> Result<i16, AppError> {
    if !percent.is_finite() || !(0.0..=100.0).contains(&percent) {
        return Err(AppError::bad_request("DEPRECIATION_OUT_OF_RANGE"));
    }
    let scaled = percent * 100.0;
    let rounded = scaled.round();
    if (scaled - rounded).abs() > 1e-9 {
        return Err(AppError::bad_request("DEPRECIATION_TOO_PRECISE"));
    }
    if rounded == 0.0 {
        return Ok(0);
    }
    format!("{rounded:.0}")
        .parse::<i16>()
        .map_err(|_| AppError::bad_request("INVALID_DEPRECIATION"))
}

pub(crate) fn bps_to_percent(bps: i16) -> f64 {
    f64::from(bps) / 100.0
}

pub(crate) fn require_trimmed_len(
    field: &str,
    raw: &str,
    max_len: usize,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", field));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn optional_trimmed_len(
    field: &str,
    raw: Option<String>,
    max_len: Option<usize>,
) -> Result<Option<String>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if let Some(limit) = max_len
        && trimmed.chars().count() > limit
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", limit));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn patch_trimmed_len(
    field: &str,
    raw: PatchField<String>,
    max_len: Option<usize>,
) -> Result<PatchField<String>, AppError> {
    let normalized = raw.normalize();
    if let PatchField::Set(ref val) = normalized
        && let Some(limit) = max_len
        && val.chars().count() > limit
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", limit));
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::{
        InventoryStatusKey, bps_to_percent, parse_optional_uuid_filter, percent_to_bps,
        require_trimmed_len,
    };
    use service_kit::error::AppError;
    use uuid::Uuid;

    #[test]
    fn percent_to_bps_accepts_bounds_and_two_decimals() {
        assert_eq!(percent_to_bps(0.0).ok(), Some(0));
        assert_eq!(percent_to_bps(10.25).ok(), Some(1025));
        assert_eq!(percent_to_bps(19.99).ok(), Some(1999));
        assert_eq!(percent_to_bps(100.0).ok(), Some(10000));
        assert!((bps_to_percent(1025) - 10.25).abs() < f64::EPSILON);
    }

    #[test]
    fn percent_to_bps_rejects_out_of_range_non_finite_and_excess_precision() {
        for bad in [
            -0.01,
            100.01,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            10.125,
            10.001,
        ] {
            let err = percent_to_bps(bad).err();
            assert!(
                matches!(err, Some(AppError::BadRequest { .. })),
                "expected 400 for {bad}"
            );
        }
    }

    #[test]
    fn status_key_round_trips_all_six_variants() {
        let expected = [
            (InventoryStatusKey::Available, "AVAILABLE"),
            (InventoryStatusKey::LoanPending, "LOAN_PENDING"),
            (InventoryStatusKey::LoanApproved, "LOAN_APPROVED"),
            (InventoryStatusKey::Loaned, "LOANED"),
            (InventoryStatusKey::LoanReturned, "LOAN_RETURNED"),
            (InventoryStatusKey::LoanRejected, "LOAN_REJECTED"),
            (InventoryStatusKey::LoanCancelled, "LOAN_CANCELLED"),
        ];
        for (variant, raw) in expected {
            assert_eq!(variant.as_db(), raw);
            assert_eq!(InventoryStatusKey::from_db(raw).ok(), Some(variant));
        }
        assert!(InventoryStatusKey::from_db("UNKNOWN").is_err());
    }

    #[test]
    fn require_trimmed_len_enforces_non_empty_and_char_limit() {
        assert_eq!(
            require_trimmed_len("Kode", "  KAT-1  ", 10).ok(),
            Some("KAT-1".to_owned())
        );
        assert!(matches!(
            require_trimmed_len("Kode", "   ", 10),
            Err(AppError::BadRequest { .. })
        ));
        let max_utf8 = "é".repeat(50);
        assert_eq!(
            require_trimmed_len("Kode", &max_utf8, 50).ok(),
            Some(max_utf8)
        );
        assert!(matches!(
            require_trimmed_len("Kode", &"a".repeat(51), 50),
            Err(AppError::BadRequest { .. })
        ));
    }

    #[test]
    fn optional_uuid_filter_treats_blank_and_all_as_none_and_rejects_garbage() {
        for none in [None, Some(""), Some("   "), Some("all"), Some(" ALL ")] {
            assert_eq!(
                parse_optional_uuid_filter("statusId", none).ok(),
                Some(None)
            );
        }
        let id = Uuid::new_v4();
        assert_eq!(
            parse_optional_uuid_filter("statusId", Some(&id.to_string())).ok(),
            Some(Some(id))
        );
        assert!(matches!(
            parse_optional_uuid_filter("statusId", Some("not-a-uuid")),
            Err(AppError::BadRequest { .. })
        ));
    }
}
