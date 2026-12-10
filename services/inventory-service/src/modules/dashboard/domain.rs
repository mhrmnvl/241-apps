use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryNamedTotalDto {
    pub name: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssetDashboardDto {
    pub total: i64,
    pub by_status: Vec<InventoryNamedTotalDto>,
    pub by_condition: Vec<InventoryNamedTotalDto>,
}

impl AssetDashboardDto {
    pub fn from_groups(
        by_status: Vec<InventoryNamedTotalDto>,
        by_condition: Vec<InventoryNamedTotalDto>,
    ) -> Self {
        let total = by_status.iter().map(|entry| entry.total).sum();
        Self {
            total,
            by_status,
            by_condition,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LoanDashboardDto {
    pub active: i64,
    pub overdue: i64,
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate, Utc};
    use chrono_tz::Asia::Jakarta;
    use platform_core::time::jakarta_date;

    use super::{AssetDashboardDto, InventoryNamedTotalDto};

    #[test]
    fn from_groups_sums_status_totals_and_handles_empty_input() {
        let empty = AssetDashboardDto::from_groups(vec![], vec![]);
        assert_eq!(
            empty,
            AssetDashboardDto {
                total: 0,
                by_status: vec![],
                by_condition: vec![],
            }
        );

        let populated = AssetDashboardDto::from_groups(
            vec![
                InventoryNamedTotalDto {
                    name: "Available".to_owned(),
                    total: 3,
                },
                InventoryNamedTotalDto {
                    name: "Loaned".to_owned(),
                    total: 2,
                },
            ],
            vec![InventoryNamedTotalDto {
                name: "Baik".to_owned(),
                total: 5,
            }],
        );
        assert_eq!(populated.total, 5);
        assert_eq!(populated.by_status.len(), 2);
        assert_eq!(populated.by_condition.len(), 1);
    }

    #[test]
    fn overdue_boundary_follows_asia_jakarta_calendar_day() -> Result<(), Box<dyn std::error::Error>>
    {
        let due_date = NaiveDate::from_ymd_opt(2026, 12, 9).ok_or("invalid date")?;
        let before_jakarta_midnight =
            DateTime::parse_from_rfc3339("2026-12-09T16:59:59Z")?.with_timezone(&Utc);
        let after_jakarta_midnight =
            DateTime::parse_from_rfc3339("2026-12-09T17:00:00Z")?.with_timezone(&Utc);

        assert!(due_date >= jakarta_date(before_jakarta_midnight, Jakarta));
        assert!(due_date < jakarta_date(after_jakarta_midnight, Jakarta));
        Ok(())
    }
}
