use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayrollRunKind {
    Original,
    Adjustment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayrollRunStatus {
    Draft,
    Submitted,
    Approved,
}

impl PayrollRunStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::Approved => "APPROVED",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct PayrollRunsQuery {
    pub year: Option<i32>,
    pub status: Option<PayrollRunStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunTotalsRef {
    pub employee_count: i64,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunRef {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub status: PayrollRunStatus,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub approved_at: Option<String>,
    pub created_at: String,
    pub totals: PayrollRunTotalsRef,
}

impl PayrollRunRef {
    pub(super) fn is_valid(&self) -> bool {
        self.year >= 1
            && (1..=12).contains(&self.month)
            && self.sequence >= 1
            && self.totals.employee_count >= 0
    }
}
