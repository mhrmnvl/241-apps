use serde::Deserialize;
use service_kit::patch::PatchField;
use utoipa::ToSchema;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateLocationInput {
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub room: Option<String>,
    pub rack: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLocationInput {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub building: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub room: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub rack: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
}
