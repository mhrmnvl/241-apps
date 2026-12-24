use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryNamedTotalDto {
    pub name: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssetDashboardDto {
    pub total: i64,
    pub by_status: Vec<InventoryNamedTotalDto>,
    pub by_condition: Vec<InventoryNamedTotalDto>,
}

impl AssetDashboardDto {
    pub(crate) fn from_groups(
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
pub(crate) struct LoanDashboardDto {
    pub active: i64,
    pub overdue: i64,
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use jiff::civil::date;
    use platform_core::time::{jakarta_date, jakarta_tz};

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
        let tz = jakarta_tz();
        let due_date = date(2026, 12, 9);
        let before_jakarta_midnight: Timestamp = "2026-12-09T16:59:59Z".parse()?;
        let after_jakarta_midnight: Timestamp = "2026-12-09T17:00:00Z".parse()?;

        assert!(due_date >= jakarta_date(before_jakarta_midnight, &tz));
        assert!(due_date < jakarta_date(after_jakarta_midnight, &tz));
        Ok(())
    }
}
