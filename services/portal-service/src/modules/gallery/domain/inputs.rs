use chrono::{DateTime, NaiveDate, Utc};
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAlbumInput {
    pub title: String,
    pub description: Option<String>,
    #[schema(value_type = NaiveDate)]
    pub event_date: String,
    pub cover_file_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAlbumInput {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    #[schema(value_type = Option<NaiveDate>)]
    pub event_date: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub cover_file_id: PatchField<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AddAlbumPhotoInput {
    pub file_id: Uuid,
    pub caption: Option<String>,
    pub alt_text: String,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAlbumPhotoInput {
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub caption: PatchField<String>,
    pub alt_text: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReorderAlbumPhotosInput {
    pub photo_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishAlbumInput {
    pub version: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbumVersionInput {
    pub version: i32,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminAlbumListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicAlbumListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicAlbumDetailQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(crate) struct ValidatedAlbumCreate {
    pub title: String,
    pub base_slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_file_id: Option<Uuid>,
}

pub(crate) struct ValidatedAlbumUpdate {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub description: PatchField<String>,
    pub event_date: Option<NaiveDate>,
    pub cover_file_id: PatchField<Uuid>,
}

pub(crate) struct ValidatedAlbumPhotoAdd {
    pub file_id: Uuid,
    pub caption: Option<String>,
    pub alt_text: String,
}

pub(crate) struct ValidatedAlbumPhotoUpdate {
    pub caption: PatchField<String>,
    pub alt_text: Option<String>,
}
