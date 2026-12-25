use jiff::Timestamp;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::FiscalPeriod;
use crate::shared::enums::FiscalPeriodStatus;

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListFiscalPeriodsQuery {
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReopenFiscalPeriodRequest {
    pub reopen_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FiscalPeriodDto {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub status: FiscalPeriodStatus,
    pub closed_by_id: Option<Uuid>,
    pub closed_by_name: Option<String>,
    pub closed_at: Option<Timestamp>,
    pub reopen_reason: Option<String>,
    pub reopened_by_id: Option<Uuid>,
    pub reopened_by_name: Option<String>,
    pub reopened_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

actor_names!(FiscalPeriodDto { closed_by_id => closed_by_name, reopened_by_id => reopened_by_name });

impl From<FiscalPeriod> for FiscalPeriodDto {
    fn from(entity: FiscalPeriod) -> Self {
        Self {
            id: entity.id,
            year: entity.year,
            month: entity.month,
            status: entity.status,
            closed_by_id: entity.closed_by_id,
            closed_by_name: None,
            closed_at: entity.closed_at,
            reopen_reason: entity.reopen_reason,
            reopened_by_id: entity.reopened_by_id,
            reopened_by_name: None,
            reopened_at: entity.reopened_at,
            created_at: entity.created_at,
            updated_at: entity.updated_at,
        }
    }
}
