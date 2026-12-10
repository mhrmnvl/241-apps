use chrono::{DateTime, Utc};
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::fee_configs::domain::{FeePackageItemRow, FeePackageRow};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListFeePackagesQuery {
    pub is_active: Option<bool>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FeePackageItemInput {
    pub fee_type_id: Uuid,
    pub amount: i64,
    #[serde(default)]
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateFeePackageRequest {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub max_installment_semesters: Option<i32>,
    #[serde(default)]
    pub is_active: Option<bool>,
    pub items: Vec<FeePackageItemInput>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFeePackageRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    #[serde(default)]
    pub max_installment_semesters: Option<i32>,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub items: Option<Vec<FeePackageItemInput>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FeePackageItemDto {
    pub id: Uuid,
    pub fee_package_id: Uuid,
    pub fee_type_id: Uuid,
    pub amount: i64,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FeePackageDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub max_installment_semesters: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<FeePackageItemDto>,
}

impl From<FeePackageItemRow> for FeePackageItemDto {
    fn from(item: FeePackageItemRow) -> Self {
        Self {
            id: item.id,
            fee_package_id: item.fee_package_id,
            fee_type_id: item.fee_type_id,
            amount: item.amount,
            sort_order: item.sort_order,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

impl From<FeePackageRow> for FeePackageDto {
    fn from(pkg: FeePackageRow) -> Self {
        Self {
            id: pkg.id,
            code: pkg.code,
            name: pkg.name,
            description: pkg.description,
            max_installment_semesters: pkg.max_installment_semesters,
            is_active: pkg.is_active,
            created_at: pkg.created_at,
            updated_at: pkg.updated_at,
            items: pkg.items.into_iter().map(FeePackageItemDto::from).collect(),
        }
    }
}
