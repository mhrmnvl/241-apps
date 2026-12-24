use jiff::Timestamp;
use platform_core::error::Refusal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisPreviewQuery {
    pub academic_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisPreviewRowDto {
    pub application_id: Uuid,
    pub applicant_name: String,
    pub registration_number: String,
    pub grade_level: i32,
    pub previous: Option<String>,
    pub nis: String,
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisSkippedDto {
    pub application_id: Uuid,
    pub applicant_name: String,
    pub registration_number: String,
    pub refusal: Refusal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisPreviewDto {
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub locked: bool,
    pub changes: i64,
    pub created: i64,
    pub rows: Vec<NisPreviewRowDto>,
    pub skipped: Vec<NisSkippedDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ComposeNisRequest {
    pub academic_year_id: Uuid,
    pub expected_changes: i64,
    #[serde(default)]
    pub sync_students: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisFailureDto {
    pub application_id: Uuid,
    pub refusal: Refusal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisComposeDto {
    pub academic_year_id: Uuid,
    pub written: i64,
    pub created: i64,
    pub changed: i64,
    pub failed: Vec<NisFailureDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LockNisRequest {
    pub academic_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NisLockDto {
    pub academic_year_id: Uuid,
    pub locked_at: Timestamp,
    pub locked_by_id: Uuid,
}
