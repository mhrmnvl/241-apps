use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_NAME_CHARS: usize = 120;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectGroupDto {
    pub id: Uuid,
    pub name: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveSubjectGroupRequest {
    #[schema(max_length = 120)]
    pub name: String,
}

impl SaveSubjectGroupRequest {
    pub(crate) fn validate(self) -> Result<String, AppError> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "subjectGroupName"));
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(AppError::bad_request("FIELD_TOO_LONG")
                .with("field", "subjectGroupName")
                .with("max", MAX_NAME_CHARS));
        }
        Ok(name.to_owned())
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveSubjectOrderRequest {
    pub blocks: Vec<SubjectOrderBlock>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectOrderBlock {
    pub group_id: Option<Uuid>,
    pub subject_ids: Vec<Uuid>,
}
