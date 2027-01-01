use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

use super::subjects::{MAX_BULK_ITEMS, validate_hours_per_week, validate_passing_score};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumSubjectChange {
    pub id: Uuid,
    pub hours_per_week: Option<i32>,
    pub passing_score: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkUpdateCurriculumSubjectsRequest {
    pub items: Vec<CurriculumSubjectChange>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkUpdateCurriculumSubjectsResultDto {
    pub updated: u64,
}

impl BulkUpdateCurriculumSubjectsRequest {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        if self.items.is_empty() {
            return Err(AppError::bad_request("NO_SUBJECT_SELECTED"));
        }
        if self.items.len() > MAX_BULK_ITEMS {
            return Err(AppError::bad_request("TOO_MANY_ITEMS").with("max", MAX_BULK_ITEMS));
        }
        let mut seen = HashSet::with_capacity(self.items.len());
        for item in &self.items {
            if !seen.insert(item.id) {
                return Err(AppError::conflict("DUPLICATE_RECORD"));
            }
            if let Some(hours) = item.hours_per_week {
                validate_hours_per_week(hours)?;
            }
            if let Some(score) = item.passing_score {
                validate_passing_score(score)?;
            }
        }
        Ok(())
    }
}
