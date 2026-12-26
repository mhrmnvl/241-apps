use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::Value;
use service_kit::stored_as_text;
use sqlx::FromRow;
use uuid::Uuid;

use crate::clients::profile_lookup::SchoolProfileRef;
use crate::modules::attachments::AttachmentRecord;
use crate::modules::cases::CaseStatus;
use crate::modules::incidents::IncidentKind;
use crate::modules::letters::domain::{
    LetterSubjectKind, LetterType, LetterheadDto, SignerRoleSlot,
};

stored_as_text!(SignerRoleSlot);

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::letters) struct LetterSettingsRecord {
    pub id: Uuid,
    pub institution_code: String,
    pub academic_year_code: String,
    pub number_pattern: String,
    pub default_city: String,
    pub arabic_institution_name: String,
    pub institution_title: String,
    pub accreditation_bar: Option<String>,
    pub closing_motto_arabic: String,
    pub logo_attachment_id: Option<Uuid>,
    pub stamp_attachment_id: Option<Uuid>,
    pub updated_by_id: Option<Uuid>,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl LetterSettingsRecord {
    pub(crate) fn letterhead(&self, school: &SchoolProfileRef) -> LetterheadDto {
        let s = self;
        LetterheadDto {
            institution_code: s.institution_code.clone(),
            academic_year_code: s.academic_year_code.clone(),
            number_pattern: s.number_pattern.clone(),
            default_city: s.default_city.clone(),
            arabic_institution_name: s.arabic_institution_name.clone(),
            institution_title: s.institution_title.clone(),
            address_lines: school.address.clone().unwrap_or_default(),
            phone: school.phone.clone(),
            email: school.email.clone(),
            accreditation_bar: s.accreditation_bar.clone(),
            closing_motto_arabic: s.closing_motto_arabic.clone(),
            logo_attachment_id: s.logo_attachment_id,
            stamp_attachment_id: s.stamp_attachment_id,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::letters) struct LetterSignerRecord {
    pub id: Uuid,
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub role_slot: SignerRoleSlot,
    pub signature_attachment_id: Option<Uuid>,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(in crate::modules::letters) struct LetterCounterRecord {
    pub letter_type: LetterType,
    pub year: i32,
    pub last_number: i32,
    pub max_issued_sequence: i32,
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::letters) struct LetterSubjectRecord {
    pub id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis_snapshot: Option<String>,
    pub name_snapshot: String,
    pub class_or_role_snapshot: Option<String>,
    pub institution_snapshot: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone)]
pub(in crate::modules::letters) struct LetterAttachmentRecord {
    pub id: Uuid,
    pub letter_id: Uuid,
    pub source_incident_evidence_id: Option<Uuid>,
    pub label: String,
    pub include_in_print: bool,
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub attachment: AttachmentRecord,
}

#[derive(Debug, Clone)]
pub(in crate::modules::letters) struct LinkedLetterIncidentRecord {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub occurred_on: Date,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub(in crate::modules::letters) struct LinkedLetterCaseRecord {
    pub id: Uuid,
    pub case_number: String,
    pub title: String,
    pub status: CaseStatus,
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::letters) struct LinkedLetterActivityRecord {
    pub id: Uuid,
    pub title: String,
    pub start_date: jiff_sqlx::Date,
    pub end_date: jiff_sqlx::Date,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Holds the four independent boolean signature and stamp fields for insert"
)]
pub(in crate::modules::letters) struct NewLetter<'a> {
    pub letter_type: LetterType,
    pub warning_level: Option<i16>,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<&'a str>,
    pub letter_year: i32,
    pub letter_date: Date,
    pub city: &'a str,
    pub subject: &'a str,
    pub attachment_label: &'a str,
    pub subject_kind: LetterSubjectKind,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis_snapshot: Option<&'a str>,
    pub student_name_snapshot: Option<&'a str>,
    pub classroom_name_snapshot: Option<&'a str>,
    pub birth_place_date_snapshot: Option<&'a str>,
    pub parent_name_snapshot: Option<&'a str>,
    pub recipient_name: Option<&'a str>,
    pub recipient_address: Option<&'a str>,
    pub details_json: Value,
    pub body_text: &'a str,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub primary_signer_id: Option<Uuid>,
    pub secondary_signer_id: Option<Uuid>,
    pub include_student_signature: bool,
    pub include_parent_signature: bool,
    pub use_digital_signature: bool,
    pub use_digital_stamp: bool,
    pub notes: Option<&'a str>,
    pub created_by_id: Uuid,
}

pub(in crate::modules::letters) struct NewLetterSubject {
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis_snapshot: Option<String>,
    pub name_snapshot: String,
    pub class_or_role_snapshot: Option<String>,
    pub institution_snapshot: Option<String>,
    pub sort_order: i32,
}
