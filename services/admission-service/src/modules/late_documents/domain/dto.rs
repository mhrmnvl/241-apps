use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{AdmissionDocumentStatus, AdmissionStatus};
use crate::shared::http_utils::{deserialize_optional_from_str, deserialize_optional_uuid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LateDocumentStatus {
    Missing,
    Pending,
    Rejected,
    Approved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LateDocumentUrgency {
    OnTime,
    Late,
    Overdue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LateDocumentStatusFilter {
    Open,
    Missing,
    Pending,
    Rejected,
    Approved,
}

impl LateDocumentStatusFilter {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::Missing => "MISSING",
            Self::Pending => "PENDING",
            Self::Rejected => "REJECTED",
            Self::Approved => "APPROVED",
        }
    }
}

impl fmt::Display for LateDocumentStatusFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for LateDocumentStatusFilter {
    type Err = &'static str;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "OPEN" => Ok(Self::Open),
            "MISSING" => Ok(Self::Missing),
            "PENDING" => Ok(Self::Pending),
            "REJECTED" => Ok(Self::Rejected),
            "APPROVED" => Ok(Self::Approved),
            _ => Err("late document status must be OPEN, MISSING, PENDING, REJECTED, or APPROVED"),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LateDocumentQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub document_type_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_from_str")]
    #[param(value_type = Option<LateDocumentStatusFilter>)]
    pub status: Option<LateDocumentStatusFilter>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum DecideLateDocumentStatus {
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecideLateDocumentRequest {
    pub status: DecideLateDocumentStatus,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
pub(crate) struct UploadLateDocumentForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LateDocumentRowDto {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub application_status: AdmissionStatus,
    pub wave_name: String,
    pub grade_level: Option<i32>,
    pub document_type_id: Uuid,
    pub document_type_name: String,
    pub document_id: Option<Uuid>,
    pub file_id: Option<Uuid>,
    pub file_name: Option<String>,
    pub file_mime_type: Option<String>,
    pub status: LateDocumentStatus,
    pub urgency: LateDocumentUrgency,
    pub limit_date: Option<Timestamp>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LateDocumentYearDto {
    pub id: Uuid,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LateDocumentMissingDate {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LateDocumentCountsDto {
    pub on_time: i64,
    pub late: i64,
    pub overdue: i64,
    pub complete: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LateDocumentMetaDto {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub year: Option<LateDocumentYearDto>,
    pub dates_missing: Vec<LateDocumentMissingDate>,
    pub counts: LateDocumentCountsDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LateDocumentSavedDto {
    pub id: Uuid,
    pub document_type_id: Uuid,
    pub status: AdmissionDocumentStatus,
    pub note: Option<String>,
    pub verified_at: Option<Timestamp>,
}
