use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, AdmissionStatus};
use crate::shared::http_utils::{deserialize_optional_from_str, deserialize_optional_uuid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DocumentReviewTab {
    Waiting,
    Revision,
    Done,
}

impl DocumentReviewTab {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Revision => "revision",
            Self::Done => "done",
        }
    }
}

impl fmt::Display for DocumentReviewTab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DocumentReviewTab {
    type Err = &'static str;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "waiting" => Ok(Self::Waiting),
            "revision" => Ok(Self::Revision),
            "done" => Ok(Self::Done),
            _ => Err("tab must be waiting, revision, or done"),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReviewQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_from_str")]
    #[param(value_type = Option<DocumentReviewTab>)]
    pub tab: Option<DocumentReviewTab>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SaveDocumentDecisionStatus {
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveDocumentDecisionRequest {
    pub status: SaveDocumentDecisionStatus,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SendDocumentReviewRequest {
    #[serde(default)]
    pub data_note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentSummaryDto {
    pub approved: i64,
    pub rejected: i64,
    pub pending: i64,
    pub missing: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReviewFileDto {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub storage_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReviewDocumentDto {
    pub id: Uuid,
    pub document_type_id: Uuid,
    pub status: AdmissionDocumentStatus,
    pub note: Option<String>,
    pub verified_at: Option<Timestamp>,
    pub file: ReviewFileDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReviewDocumentSlotDto {
    pub document_type_id: Uuid,
    pub code: String,
    pub name: String,
    pub is_required: bool,
    pub document: Option<ReviewDocumentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReviewDto {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub status: AdmissionStatus,
    pub revision_note: Option<String>,
    pub submitted_at: Option<Timestamp>,
    pub payment_status: Option<AdmissionPaymentStatus>,
    pub read_only: bool,
    pub slots: Vec<ReviewDocumentSlotDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReviewRowDto {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub status: AdmissionStatus,
    pub revision_note: Option<String>,
    pub submitted_at: Option<Timestamp>,
    pub summary: DocumentSummaryDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReviewCountsDto {
    pub waiting: i64,
    pub revision: i64,
    pub done: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReviewMetaDto {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub counts: DocumentReviewCountsDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum DocumentReviewSendOutcome {
    Approved,
    RevisionRequested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReviewSendDto {
    pub status: AdmissionStatus,
    pub outcome: DocumentReviewSendOutcome,
    pub verified: bool,
}
