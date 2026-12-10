use chrono::{DateTime, NaiveDate, Utc};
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
    pub effective_from: NaiveDate,
    #[serde(default)]
    pub effective_to: Option<NaiveDate>,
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
    pub effective_from: Option<NaiveDate>,
    #[serde(default)]
    #[schema(value_type = Option<NaiveDate>)]
    pub effective_to: PatchField<NaiveDate>,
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
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub reason: String,
    pub is_active: bool,
    pub approved_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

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
            approved_by: row.approved_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
