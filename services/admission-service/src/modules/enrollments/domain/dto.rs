use platform_core::error::Refusal;
use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{AdmissionStatus, AdmissionType};
use crate::shared::http_utils::{deserialize_optional_from_str, deserialize_optional_uuid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum EnrollmentTab {
    Ready,
    Held,
    Done,
}

impl EnrollmentTab {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Held => "held",
            Self::Done => "done",
        }
    }
}

impl fmt::Display for EnrollmentTab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EnrollmentTab {
    type Err = &'static str;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "ready" => Ok(Self::Ready),
            "held" => Ok(Self::Held),
            "done" => Ok(Self::Done),
            _ => Err("tab must be ready, held, or done"),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnrollmentQueueQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_from_str")]
    #[param(value_type = Option<EnrollmentTab>)]
    pub tab: Option<EnrollmentTab>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnrollmentRowDto {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub academic_year_id: Uuid,
    pub status: AdmissionStatus,
    pub admission_type: Option<AdmissionType>,
    pub target_grade_level: Option<i32>,
    pub nis: Option<String>,
    pub nisn: Option<String>,
    pub enrolled_student_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnrollmentCountsDto {
    pub ready: i64,
    pub held: i64,
    pub done: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnrollmentYearDto {
    pub academic_year_id: Uuid,
    pub academic_year_name: Option<String>,
    pub locked: bool,
    pub locked_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnrollmentMetaDto {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub counts: EnrollmentCountsDto,
    pub years: Vec<EnrollmentYearDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessNisnInput {
    pub application_id: Uuid,
    pub nisn: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEnrollmentsRequest {
    pub application_ids: Vec<Uuid>,
    #[serde(default)]
    pub nisn: Option<Vec<ProcessNisnInput>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ProcessEnrollmentOutcome {
    Enrolled,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEnrollmentItemDto {
    pub application_id: Uuid,
    pub outcome: ProcessEnrollmentOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Refusal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEnrollmentsDto {
    pub results: Vec<ProcessEnrollmentItemDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetPlacementRequest {
    pub admission_type: AdmissionType,
    pub target_grade_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlacementDto {
    pub application_id: Uuid,
    pub admission_type: AdmissionType,
    pub target_grade_id: Uuid,
    pub target_grade_level: i32,
    pub nis_cleared: bool,
}
