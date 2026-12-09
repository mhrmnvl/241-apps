use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub year: i32,
    pub outgoing_issued_count: i64,
    pub outgoing_draft_count: i64,
    pub outgoing_reserved_count: i64,
    pub incoming_count: i64,
    pub pending_disposition_count: i64,
}
