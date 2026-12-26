use serde::{Deserialize, Serialize};
use service_kit::error::Refusal;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{RdmKind, RdmSetting};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmSettingDto {
    pub summative_types: Vec<AssessmentType>,
    pub sas_type: AssessmentType,
}

impl From<RdmSetting> for RdmSettingDto {
    fn from(value: RdmSetting) -> Self {
        Self {
            summative_types: value.summative_types,
            sas_type: value.sas_type,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReplaceRdmSettingRequest {
    pub summative_types: Vec<AssessmentType>,
    pub sas_type: AssessmentType,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmCandidatesQuery {
    pub teaching_assignment_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DownloadRdmWorkbookQuery {
    pub teaching_assignment_id: Uuid,
    pub kind: RdmKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmCandidateItemDto {
    pub id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmCandidatesResponseDto {
    pub summative: Vec<RdmCandidateItemDto>,
    pub sas: Vec<RdmCandidateItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmFillSheetSummaryDto {
    pub sheet_name: String,
    pub item_id: String,
    pub item_name: String,
    pub written: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmItemRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmFillSummaryDto {
    pub kind: RdmKind,
    pub class_subject_warning: Option<Refusal>,
    pub sheets: Vec<RdmFillSheetSummaryDto>,
    pub unmatched_rows: Vec<u32>,
    pub ambiguous_rows: Vec<u32>,
    pub missing_students: Vec<String>,
    pub items_not_sent: Vec<RdmItemRefDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmFillResponseDto {
    pub file_name: String,
    pub file_base64: String,
    pub summary: RdmFillSummaryDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum RdmImportAction {
    Create,
    Update,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmImportSheetPreviewDto {
    pub sheet_name: String,
    pub name: String,
    pub material: Option<String>,
    pub action: RdmImportAction,
    pub item_id: Option<Uuid>,
    pub scores_to_write: usize,
    pub unchanged: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmImportRefusedRowDto {
    pub sheet_name: String,
    pub row: u32,
    pub refusal: Refusal,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmImportRowIssueDto {
    pub sheet_name: String,
    pub row: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmImportPreviewDto {
    pub class_subject_warning: Option<Refusal>,
    pub sheets: Vec<RdmImportSheetPreviewDto>,
    pub unmatched_rows: Vec<RdmImportRowIssueDto>,
    pub invalid_values: Vec<RdmImportRowIssueDto>,
    pub refused_rows: Vec<RdmImportRefusedRowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmImportResponseDto {
    pub items_created: usize,
    pub items_updated: usize,
    pub scores_written: usize,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmFillUploadForm {
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    pub teaching_assignment_id: Uuid,
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    pub item_ids: Option<Vec<Uuid>>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RdmImportUploadForm {
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    pub teaching_assignment_id: Uuid,
}
