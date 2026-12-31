use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use service_kit::pagination::SortOrder;
use service_kit::patch::PatchField;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::{AcquisitionSource, CopyCondition, CopyStatus, TitleSortBy};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCopyInput {
    pub copy_code: String,
    pub condition: CopyCondition,
    pub acquisition_source: AcquisitionSource,
    pub acquired_at: Option<Date>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCopyInput {
    pub condition: Option<CopyCondition>,
    pub status: Option<CopyStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateTitleInput {
    pub category_id: Uuid,
    pub title: String,
    pub author: String,
    pub publisher: Option<String>,
    pub publish_year: Option<i16>,
    pub isbn: Option<String>,
    pub ddc_code: Option<String>,
    pub shelf_location: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTitleInput {
    pub category_id: Option<Uuid>,
    pub title: Option<String>,
    pub author: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub publisher: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<i16>)]
    pub publish_year: PatchField<i16>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub isbn: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub ddc_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub shelf_location: PatchField<String>,
    pub language: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
}

#[derive(Debug, Clone)]
pub struct ListTitlesFilter {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub available_only: bool,
    pub sort_by: TitleSortBy,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicTitleDto {
    pub title: String,
    pub author: String,
    pub category: String,
    pub available: bool,
}
