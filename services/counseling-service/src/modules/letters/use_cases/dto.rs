use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::attachments::AttachmentSummaryDto;
use crate::modules::cases::CaseStatus;
use crate::modules::incidents::IncidentKind;
use crate::modules::letters::domain::{
    LetterDetailsDto, LetterSignerSnapshotDto, LetterStatus, LetterSubjectKind, LetterType,
    LetterheadDto,
};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterSubjectDto {
    pub id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub name: String,
    pub class_or_role: Option<String>,
    pub institution: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterAttachmentDto {
    pub id: Uuid,
    pub letter_id: Uuid,
    pub source_incident_evidence_id: Option<Uuid>,
    pub label: String,
    pub include_in_print: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub attachment: AttachmentSummaryDto,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LinkedLetterIncidentDto {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub occurred_on: NaiveDate,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LinkedLetterCaseDto {
    pub id: Uuid,
    pub case_number: String,
    pub title: String,
    pub status: CaseStatus,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LinkedLetterActivityDto {
    pub id: Uuid,
    pub title: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterSummaryDto {
    pub id: Uuid,
    pub letter_type: LetterType,
    pub warning_level: Option<i16>,
    pub status: LetterStatus,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub letter_year: i32,
    pub sequence_number: Option<i32>,
    pub letter_number: Option<String>,
    pub letter_date: NaiveDate,
    pub city: String,
    pub subject: String,
    pub attachment_label: String,
    pub subject_kind: LetterSubjectKind,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: Option<String>,
    pub classroom_name: Option<String>,
    pub recipient_name: Option<String>,
    pub subject_count: i64,
    pub attachment_count: i64,
    pub has_signed_archive: bool,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub issued_at: Option<DateTime<Utc>>,
    pub voided_at: Option<DateTime<Utc>>,
    pub created_by_user_id: Uuid,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Exposes the four independent signature and stamp display flags in OpenAPI DTO"
)]
pub(crate) struct LetterDetailDto {
    pub id: Uuid,
    pub letter_type: LetterType,
    pub warning_level: Option<i16>,
    pub status: LetterStatus,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub letter_year: i32,
    pub sequence_number: Option<i32>,
    pub letter_number: Option<String>,
    pub letter_date: NaiveDate,
    pub city: String,
    pub subject: String,
    pub attachment_label: String,
    pub subject_kind: LetterSubjectKind,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: Option<String>,
    pub classroom_name: Option<String>,
    pub birth_place_date: Option<String>,
    pub parent_name: Option<String>,
    pub recipient_name: Option<String>,
    pub recipient_address: Option<String>,
    pub details: LetterDetailsDto,
    pub body_text: String,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub linked_incident: Option<LinkedLetterIncidentDto>,
    pub linked_case: Option<LinkedLetterCaseDto>,
    pub linked_activity: Option<LinkedLetterActivityDto>,
    pub primary_signer_id: Option<Uuid>,
    pub secondary_signer_id: Option<Uuid>,
    pub include_student_signature: bool,
    pub include_parent_signature: bool,
    pub use_digital_signature: bool,
    pub use_digital_stamp: bool,
    pub letterhead: LetterheadDto,
    pub signers: Vec<LetterSignerSnapshotDto>,
    pub subjects: Vec<LetterSubjectDto>,
    pub attachments: Vec<LetterAttachmentDto>,
    pub signed_archive: Option<AttachmentSummaryDto>,
    pub issued_at: Option<DateTime<Utc>>,
    pub issued_by_user_id: Option<Uuid>,
    pub issued_by_name: Option<String>,
    pub voided_at: Option<DateTime<Utc>>,
    pub voided_by_user_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub void_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by_user_id: Uuid,
    pub created_by_name: Option<String>,
    pub updated_by_user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
