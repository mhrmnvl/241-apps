use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use uuid::Uuid;

use super::AcademicClient;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnscheduledAssignment {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub teacher_name: String,
    pub classroom_code: String,
    pub subject_name: String,
    pub version: String,
    pub has_other_assignment: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Removal<'a> {
    classroom_id: Uuid,
    semester_id: Uuid,
    version: &'a str,
    has_other_assignment: bool,
}

#[derive(Deserialize)]
struct Outcome {
    removed: bool,
}

impl AcademicClient {
    pub async fn unscheduled_assignments(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<UnscheduledAssignment>, AppError> {
        let path = format!("/teaching-assignments/unscheduled?semesterId={semester_id}");
        self.provider.get_nested(&path).await
    }

    pub async fn remove_empty_assignment(
        &self,
        id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
        version: &str,
        has_other_assignment: bool,
    ) -> Result<bool, AppError> {
        let path = format!("/teaching-assignments/{id}/remove-empty");
        let input = Removal {
            classroom_id,
            semester_id,
            version,
            has_other_assignment,
        };
        let outcome: Outcome = self.provider.post_nested(&path, input).await?;
        Ok(outcome.removed)
    }
}
