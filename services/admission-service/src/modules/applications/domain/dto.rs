use std::collections::BTreeMap;

use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::applicant::ApplicationDetailDto;
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::shared::enums::{AdmissionStatus, AdmissionType};
use crate::shared::http_utils::{deserialize_optional_from_str, deserialize_optional_uuid};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsQuery {
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub academic_year_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WaveStatsDto {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub quota: i32,
    pub accepted: i64,
    pub filled: i64,
    pub quota_fill_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdmissionStatsDto {
    pub total: i64,
    pub by_status: BTreeMap<String, i64>,
    pub waves: Vec<WaveStatsDto>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListApplicationsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_from_str")]
    #[param(value_type = Option<AdmissionStatus>)]
    pub status: Option<AdmissionStatus>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminRegisterApplicantRequest {
    pub full_name: String,
    pub email: String,
    #[serde(default)]
    pub phone: Option<String>,
    pub password: String,
    pub password_confirm: String,
    pub wave_id: Uuid,
    #[serde(default)]
    pub admission_type: Option<AdmissionType>,
    #[serde(default)]
    pub target_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum VerifyDocumentStatus {
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VerifyDocumentRequest {
    pub status: VerifyDocumentStatus,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RequestRevisionRequest {
    pub note: String,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcceptApplicationRequest {
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RejectApplicationRequest {
    pub reason: String,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollApplicantRequest {
    #[serde(default)]
    pub nis: Option<String>,
    #[serde(default)]
    pub nisn: Option<String>,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub classroom_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationReviewDto {
    #[serde(flatten)]
    pub application: ApplicationDetailDto,
    pub duplicate_nik_count: i64,
    pub document_types: Vec<DocumentTypeSummaryDto>,
    pub wave_is_full: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrolledStudentSummaryDto {
    pub id: Uuid,
    pub parents_linked: i64,
    pub enrollment_created: bool,
    pub already_enrolled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrolledApplicationDto {
    #[serde(flatten)]
    pub application: ApplicationDetailDto,
    pub student: EnrolledStudentSummaryDto,
}
actor_names!(ApplicationReviewDto { ; application });
