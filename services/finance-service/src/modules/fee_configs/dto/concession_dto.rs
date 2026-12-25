use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::fee_configs::domain::ConcessionRow;
use crate::shared::enums::DiscountType;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListStudentFeeConcessionsQuery {
    pub user_id: Option<Uuid>,
    pub fee_type_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateStudentFeeConcessionRequest {
    pub user_id: Uuid,
    pub fee_type_id: Uuid,
    pub discount_type: DiscountType,
    pub discount_value: i64,
    pub effective_from: Date,
    #[serde(default)]
    pub effective_to: Option<Date>,
    pub reason: String,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStudentFeeConcessionRequest {
    #[serde(default)]
    pub discount_type: Option<DiscountType>,
    #[serde(default)]
    pub discount_value: Option<i64>,
    #[serde(default)]
    pub effective_from: Option<Date>,
    #[serde(default)]
    #[schema(value_type = Option<Date>)]
    pub effective_to: PatchField<Date>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentFeeConcessionDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub fee_type_id: Uuid,
    pub discount_type: DiscountType,
    pub discount_value: i64,
    pub effective_from: Date,
    pub effective_to: Option<Date>,
    pub reason: String,
    pub is_active: bool,
    pub approved_by_id: Uuid,
    pub approved_by_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

actor_names!(StudentFeeConcessionDto { approved_by_id => approved_by_name });

impl From<ConcessionRow> for StudentFeeConcessionDto {
    fn from(row: ConcessionRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            fee_type_id: row.fee_type_id,
            discount_type: row.discount_type,
            discount_value: row.discount_value,
            effective_from: row.effective_from,
            effective_to: row.effective_to,
            reason: row.reason,
            is_active: row.is_active,
            approved_by_id: row.approved_by_id,
            approved_by_name: None,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
