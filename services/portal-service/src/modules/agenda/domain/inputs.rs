use chrono::{DateTime, Utc};
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::models::AgendaScope;
use crate::shared::visibility::ContentStatus;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAgendaInput {
    pub title: String,
    pub description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
    pub cover_file_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAgendaInput {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub location: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub cover_file_id: PatchField<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishAgendaInput {
    pub version: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AgendaVersionInput {
    pub version: i32,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminAgendaListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<ContentStatus>,
    pub search: Option<String>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicAgendaListQuery {
    pub scope: Option<AgendaScope>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(crate) struct ValidatedAgendaCreate {
    pub title: String,
    pub base_slug: String,
    pub description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
    pub cover_file_id: Option<Uuid>,
}

pub(crate) struct ValidatedAgendaUpdate {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub cover_file_id: PatchField<Uuid>,
}
