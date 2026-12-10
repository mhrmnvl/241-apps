use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::FiscalPeriod;
use crate::shared::enums::FiscalPeriodStatus;

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListFiscalPeriodsQuery {
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReopenFiscalPeriodRequest {
    pub reopen_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FiscalPeriodDto {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub status: FiscalPeriodStatus,
    pub closed_by: Option<Uuid>,
    pub closed_at: Option<DateTime<Utc>>,
    pub reopen_reason: Option<String>,
    pub reopened_by: Option<Uuid>,
    pub reopened_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<FiscalPeriod> for FiscalPeriodDto {
    fn from(entity: FiscalPeriod) -> Self {
        Self {
            id: entity.id,
            year: entity.year,
            month: entity.month,
            status: entity.status,
            closed_by: entity.closed_by,
            closed_at: entity.closed_at,
            reopen_reason: entity.reopen_reason,
            reopened_by: entity.reopened_by,
            reopened_at: entity.reopened_at,
            created_at: entity.created_at,
            updated_at: entity.updated_at,
        }
    }
}
