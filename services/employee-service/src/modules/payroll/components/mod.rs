pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::{AttendanceDriver, SalaryComponentType};
use crate::state::EmployeeState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SalaryComponentDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub comp_type: SalaryComponentType,
    pub driver: Option<AttendanceDriver>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSalaryComponentInput {
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub comp_type: SalaryComponentType,
    #[serde(default)]
    pub driver: Option<AttendanceDriver>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSalaryComponentInput {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub comp_type: Option<SalaryComponentType>,
    #[serde(default)]
    #[schema(value_type = Option<AttendanceDriver>)]
    pub driver: PatchField<AttendanceDriver>,
    pub is_active: Option<bool>,
}

pub(super) fn router() -> Router<EmployeeState> {
    http::router()
}
