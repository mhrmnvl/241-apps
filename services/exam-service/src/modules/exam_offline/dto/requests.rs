use serde::{Deserialize, Deserializer};
use utoipa::ToSchema;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum NotePatch {
    #[default]
    Keep,
    Set(Option<String>),
}

fn deserialize_note_patch<'de, D>(deserializer: D) -> Result<NotePatch, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(NotePatch::Set)
}

fn deserialize_required_nullable_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<f64>::deserialize(deserializer)
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveOfflineScoreRequest {
    #[serde(deserialize_with = "deserialize_required_nullable_f64")]
    #[schema(required = true, nullable = true)]
    pub raw_score: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_note_patch")]
    #[schema(value_type = Option<String>, nullable = true, max_length = 300)]
    pub note: NotePatch,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RequestOfflinePublicationRequest {
    #[serde(default)]
    pub confirm_missing: Option<bool>,
}

#[derive(Debug, Clone, ToSchema)]
pub struct OfflineImportForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}
