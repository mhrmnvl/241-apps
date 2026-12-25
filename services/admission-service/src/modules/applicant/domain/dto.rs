use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::bank_accounts::BankAccountRefDto;
use crate::shared::enums::{AdmissionDocumentRequirement, AdmissionType};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdmissionGradeDto {
    pub id: Uuid,
    pub level: i32,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicRegisterApplicantRequest {
    pub full_name: String,
    pub email: String,
    #[serde(default)]
    pub phone: Option<String>,
    pub password: String,
    pub password_confirm: String,
    #[serde(default)]
    pub admission_type: Option<AdmissionType>,
    #[serde(default)]
    pub target_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct RegisterApplicantInput {
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub password: String,
    pub password_confirm: String,
    pub wave_id: Option<Uuid>,
    pub admission_type: Option<AdmissionType>,
    pub target_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegisteredApplicantDto {
    pub id: Uuid,
    pub registration_number: String,
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FormOptionDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FormOptionsDto {
    pub bank_accounts: Vec<BankAccountRefDto>,
    pub religions: Vec<FormOptionDto>,
    pub occupations: Vec<FormOptionDto>,
    pub educations: Vec<FormOptionDto>,
    pub income_ranges: Vec<FormOptionDto>,
    pub financing_sources: Vec<FormOptionDto>,
    pub disability_types: Vec<FormOptionDto>,
    pub special_needs: Vec<FormOptionDto>,
    pub student_residences: Vec<FormOptionDto>,
    pub parent_residences: Vec<FormOptionDto>,
    pub transportations: Vec<FormOptionDto>,
    pub travel_distances: Vec<FormOptionDto>,
    pub travel_times: Vec<FormOptionDto>,
    pub parent_life_statuses: Vec<FormOptionDto>,
    pub domiciles: Vec<FormOptionDto>,
    pub scholarship_categories: Vec<FormOptionDto>,
    pub scholarship_provider_types: Vec<FormOptionDto>,
    pub competition_fields: Vec<FormOptionDto>,
    pub competition_levels: Vec<FormOptionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdmissionAttachmentDto {
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentTypeWithDueDateDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_required: bool,
    pub requirement: AdmissionDocumentRequirement,
    pub late_due_months: Option<i32>,
    pub due_date: Option<Timestamp>,
    pub sort_order: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct UploadPaymentProofInput {
    pub application_id: Uuid,
    pub uploaded_by_id: Uuid,
    pub bank_name: String,
    pub bank_account_id: Uuid,
    pub sender_account_name: String,
    pub transfer_date: String,
    pub file: Option<(String, Vec<u8>)>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
pub(crate) struct DocumentUploadForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
pub(crate) struct UploadPaymentProofForm {
    pub bank_name: String,
    pub bank_account_id: Uuid,
    pub sender_account_name: String,
    #[schema(format = Date)]
    pub transfer_date: String,
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}
