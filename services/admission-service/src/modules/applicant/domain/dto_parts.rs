use jiff::Timestamp;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::bank_accounts::BankAccountRefDto;
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::modules::files::FileSummaryDto;
use crate::modules::waves::dto::AcademicYearRefDto;
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, ParentRelation};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NamedRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationUserSummaryDto {
    pub id: Uuid,
    pub username: String,
    pub last_login_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationWaveDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: String,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub quota: i32,
    pub registration_fee: i64,
    pub description: Option<String>,
    pub is_active: bool,
    pub last_registration_seq: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub academic_year: Option<AcademicYearRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationParentDto {
    pub id: Uuid,
    pub application_id: Uuid,
    pub relation: ParentRelation,
    pub name: String,
    pub nik: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<Timestamp>,
    pub phone: Option<String>,
    pub occupation_id: Option<Uuid>,
    pub education_id: Option<Uuid>,
    pub income_range_id: Option<Uuid>,
    pub life_status_id: Option<Uuid>,
    pub domicile_id: Option<Uuid>,
    pub residence_id: Option<Uuid>,
    pub same_address_as_student: bool,
    pub street: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub village: Option<String>,
    pub district: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub postal_code: Option<String>,
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub is_primary: bool,
    pub occupation: Option<NamedRefDto>,
    pub education: Option<NamedRefDto>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationAchievementDto {
    pub id: Uuid,
    pub sort_order: i32,
    pub year: i32,
    pub competition_name: String,
    pub competition_field_id: Option<Uuid>,
    pub organizer: Option<String>,
    pub competition_level_id: Option<Uuid>,
    pub rank: Option<String>,
    pub file_id: Option<Uuid>,
    pub file: Option<FileSummaryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationScholarshipDto {
    pub id: Uuid,
    pub sort_order: i32,
    pub year: i32,
    pub category_id: Option<Uuid>,
    pub scholarship_name: String,
    pub provider_name: Option<String>,
    pub provider_type_id: Option<Uuid>,
    pub duration: Option<String>,
    pub kip_number: Option<String>,
    pub amount: Option<i64>,
    pub file_id: Option<Uuid>,
    pub file: Option<FileSummaryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionDocumentDto {
    pub id: Uuid,
    pub application_id: Uuid,
    pub document_type_id: Uuid,
    pub file_id: Option<Uuid>,
    pub status: AdmissionDocumentStatus,
    pub note: Option<String>,
    pub verified_by_id: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<Timestamp>,
    pub document_type: DocumentTypeSummaryDto,
    pub file: Option<FileSummaryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionPaymentDto {
    pub id: Uuid,
    pub application_id: Uuid,
    pub amount: i64,
    pub status: AdmissionPaymentStatus,
    pub proof_file_id: Option<Uuid>,
    pub bank_account_id: Option<Uuid>,
    pub bank_account: Option<BankAccountRefDto>,
    pub proof_file: Option<FileSummaryDto>,
    pub note: Option<String>,
    pub bank_name: Option<String>,
    pub sender_account_name: Option<String>,
    pub transfer_date: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub verified_by_id: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<Timestamp>,
}
actor_names!(AdmissionDocumentDto { verified_by_id => verified_by_name });
actor_names!(AdmissionPaymentDto { verified_by_id => verified_by_name });
