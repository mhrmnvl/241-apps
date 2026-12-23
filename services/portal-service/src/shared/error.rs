use serde::Serialize;
use utoipa::ToSchema;

use crate::modules::media::MediaUsageOwnerType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileUsageReference {
    pub owner_type: MediaUsageOwnerType,
    pub title: String,
    pub is_public: bool,
}
