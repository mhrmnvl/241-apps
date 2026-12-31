use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::subject_order::SubjectPlaceRow;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectLayoutEntryDto {
    pub subject_id: Uuid,
    pub parent_label: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListSubjectPlacesRequest {
    pub ids: Vec<Uuid>,
}

impl From<SubjectPlaceRow> for SubjectLayoutEntryDto {
    fn from(place: SubjectPlaceRow) -> Self {
        Self {
            subject_id: place.subject_id,
            parent_label: place.group_name,
            sort_order: place.position,
        }
    }
}
