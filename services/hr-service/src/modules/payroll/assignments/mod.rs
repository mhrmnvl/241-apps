pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::{AttendanceDriver, EffectiveAssignment, SalaryComponentType};
use crate::state::HrState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SalaryAssignmentComponentDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub comp_type: SalaryComponentType,
    pub driver: Option<AttendanceDriver>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SalaryAssignmentHolderDto {
    pub id: Uuid,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SalaryAssignmentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub component_id: Uuid,
    pub amount: Option<i64>,
    pub rate: Option<i64>,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub created_by: Uuid,
    pub component: SalaryAssignmentComponentDto,
    pub holder: SalaryAssignmentHolderDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSalaryAssignmentInput {
    pub user_id: Uuid,
    pub component_id: Uuid,
    #[serde(default)]
    pub amount: Option<i64>,
    #[serde(default)]
    pub rate: Option<i64>,
    pub effective_from: String,
}

pub(super) fn router() -> Router<HrState> {
    http::router()
}

pub async fn find_effective_on(
    pool: &PgPool,
    user_ids: &[Uuid],
    on_date: NaiveDate,
) -> Result<Vec<EffectiveAssignment>, AppError> {
    repo::find_effective_on(pool, user_ids, on_date).await
}
