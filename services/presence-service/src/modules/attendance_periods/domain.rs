use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::profile_lookup::ProfileSummary;
use crate::shared::date::month_bounds;

pub const MIN_YEAR: i32 = 2000;
pub const MAX_YEAR: i32 = 2100;
pub const INCOMPLETE_SAMPLE_LIMIT: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttendancePeriodStatus {
    Open,
    Closed,
}

impl AttendancePeriodStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::Closed => "CLOSED",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "OPEN" => Ok(Self::Open),
            "CLOSED" => Ok(Self::Closed),
            other => Err(AppError::internal(format!(
                "Invalid attendance period status in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendancePeriodDto {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub status: AttendancePeriodStatus,
    pub closed_at: Option<Timestamp>,
    pub closed_by_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PeriodClosedDto {
    pub closed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct IncompleteRecord {
    pub user_id: Uuid,
    pub date: Date,
}

pub(super) fn validate_year(year: i32) -> Result<i32, AppError> {
    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Err(AppError::bad_request("YEAR_OUT_OF_RANGE")
            .with("min", MIN_YEAR)
            .with("max", MAX_YEAR));
    }
    Ok(year)
}

pub(super) fn validate_period(year: i32, month: i32) -> Result<(Date, Date), AppError> {
    let month_u32 = u32::try_from(month).unwrap_or(0);
    month_bounds(year, month_u32)
}

pub(super) fn deduplicate_months(months: &[(i32, i32)]) -> (Vec<i32>, Vec<i32>) {
    let mut seen = HashSet::with_capacity(months.len());
    let mut years = Vec::with_capacity(months.len());
    let mut month_nums = Vec::with_capacity(months.len());
    for &(year, month) in months {
        if seen.insert((year, month)) {
            years.push(year);
            month_nums.push(month);
        }
    }
    (years, month_nums)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncompleteRecordDto {
    pub user_id: Uuid,
    pub display_name: Option<String>,
    pub date: Date,
}

pub(super) fn build_incomplete_dtos(
    rows: &[IncompleteRecord],
    profiles: &HashMap<Uuid, ProfileSummary>,
) -> Vec<IncompleteRecordDto> {
    rows.iter()
        .take(INCOMPLETE_SAMPLE_LIMIT)
        .map(|row| IncompleteRecordDto {
            user_id: row.user_id,
            display_name: profiles.get(&row.user_id).map(|p| p.name.clone()),
            date: row.date,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i16, m: i8, day: i8) -> Date {
        jiff::civil::date(y, m, day)
    }

    #[test]
    fn validates_year_and_period_bounds() {
        assert_eq!(validate_year(2000).ok(), Some(2000));
        assert_eq!(validate_year(2100).ok(), Some(2100));
        assert!(validate_year(1999).is_err());
        assert!(validate_year(2101).is_err());

        assert_eq!(
            validate_period(2026, 2).ok(),
            Some((d(2026, 2, 1), d(2026, 2, 28)))
        );
        assert!(validate_period(1999, 1).is_err());
        assert!(validate_period(2101, 1).is_err());
        assert!(validate_period(2026, 0).is_err());
        assert!(validate_period(2026, 13).is_err());
        assert!(validate_period(2026, -1).is_err());
    }

    #[test]
    fn deduplicates_months_and_maps_incomplete_sample() {
        let (years, months) = deduplicate_months(&[(2026, 8), (2026, 9), (2026, 8)]);
        assert_eq!(years, vec![2026, 2026]);
        assert_eq!(months, vec![8, 9]);

        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let rows: Vec<IncompleteRecord> = (0..12)
            .map(|idx| IncompleteRecord {
                user_id: if idx == 0 { u1 } else { u2 },
                date: d(2026, 8, idx + 1),
            })
            .collect();
        let profiles = HashMap::from([(
            u1,
            ProfileSummary {
                user_id: u1,
                username: "E-1".to_owned(),
                is_active: true,
                name: "Ahmad".to_owned(),
                avatar_storage_key: None,
            },
        )]);
        let dtos = build_incomplete_dtos(&rows, &profiles);
        assert_eq!(dtos.len(), 10);
        assert_eq!(dtos[0].display_name.as_deref(), Some("Ahmad"));
        assert_eq!(dtos[1].display_name, None);
    }
}
