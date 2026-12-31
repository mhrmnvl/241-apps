use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

use super::editorial::trim_bounds;

const MAX_DOWNLOADS: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileDownloadDto {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub file_id: Uuid,
}

pub(super) fn validate_downloads(
    input: Vec<SchoolProfileDownloadDto>,
) -> Result<Vec<SchoolProfileDownloadDto>, AppError> {
    if input.len() > MAX_DOWNLOADS {
        return Err(AppError::bad_request("TOO_MANY_DOWNLOADS").with("max", MAX_DOWNLOADS));
    }
    input
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileDownloadDto {
                title: trim_bounds(&item.title, 1, 100, "downloadTitle")?,
                description: trim_bounds(&item.description, 0, 200, "downloadDescription")?,
                file_id: item.file_id,
            })
        })
        .collect()
}
