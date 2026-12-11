use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::letters::domain::{
    LetterDetailsDto, LetterStatus, LetterSubjectKind, LetterType,
};

#[derive(Debug, Clone, FromRow)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Maps the four independent boolean signature and stamp columns"
)]
pub(in crate::modules::letters) struct LetterRecordRow {
    pub id: Uuid,
    pub letter_type: String,
    pub warning_level: Option<i16>,
    pub status: String,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub letter_year: i32,
    pub sequence_number: Option<i32>,
    pub letter_number: Option<String>,
    pub letter_date: jiff_sqlx::Date,
    pub city: String,
    pub subject: String,
    pub attachment_label: String,
    pub subject_kind: String,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: Option<String>,
    pub classroom_name_snapshot: Option<String>,
    pub birth_place_date_snapshot: Option<String>,
    pub parent_name_snapshot: Option<String>,
    pub recipient_name: Option<String>,
    pub recipient_address: Option<String>,
    pub details_json: Value,
    pub body_text: String,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub primary_signer_id: Option<Uuid>,
    pub secondary_signer_id: Option<Uuid>,
    pub include_student_signature: bool,
    pub include_parent_signature: bool,
    pub use_digital_signature: bool,
    pub use_digital_stamp: bool,
    pub letterhead_snapshot: Option<Value>,
    pub signers_snapshot: Option<Value>,
    pub signed_archive_attachment_id: Option<Uuid>,
    pub issued_at: Option<jiff_sqlx::Timestamp>,
    pub issued_by_user_id: Option<Uuid>,
    pub voided_at: Option<jiff_sqlx::Timestamp>,
    pub voided_by_user_id: Option<Uuid>,
    pub void_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by_user_id: Uuid,
    pub updated_by_user_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub subject_count: i64,
    pub attachment_count: i64,
}

#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Represents the four independent boolean signature and stamp columns"
)]
pub(in crate::modules::letters) struct LetterRecord {
    pub id: Uuid,
    pub letter_type: LetterType,
    pub warning_level: Option<i16>,
    pub status: LetterStatus,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub letter_year: i32,
    pub sequence_number: Option<i32>,
    pub letter_number: Option<String>,
    pub letter_date: Date,
    pub city: String,
    pub subject: String,
    pub attachment_label: String,
    pub subject_kind: LetterSubjectKind,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: Option<String>,
    pub classroom_name_snapshot: Option<String>,
    pub birth_place_date_snapshot: Option<String>,
    pub parent_name_snapshot: Option<String>,
    pub recipient_name: Option<String>,
    pub recipient_address: Option<String>,
    pub details: LetterDetailsDto,
    pub body_text: String,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub primary_signer_id: Option<Uuid>,
    pub secondary_signer_id: Option<Uuid>,
    pub include_student_signature: bool,
    pub include_parent_signature: bool,
    pub use_digital_signature: bool,
    pub use_digital_stamp: bool,
    pub letterhead_snapshot: Option<Value>,
    pub signers_snapshot: Option<Value>,
    pub signed_archive_attachment_id: Option<Uuid>,
    pub issued_at: Option<Timestamp>,
    pub issued_by_user_id: Option<Uuid>,
    pub voided_at: Option<Timestamp>,
    pub voided_by_user_id: Option<Uuid>,
    pub void_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by_user_id: Uuid,
    pub updated_by_user_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub subject_count: i64,
    pub attachment_count: i64,
}

impl TryFrom<LetterRecordRow> for LetterRecord {
    type Error = AppError;

    #[expect(
        clippy::too_many_lines,
        reason = "Maps 46-column SQL row 1-to-1 into typed LetterRecord"
    )]
    fn try_from(row: LetterRecordRow) -> Result<Self, Self::Error> {
        let details: LetterDetailsDto = serde_json::from_value(row.details_json)
            .map_err(|e| AppError::internal(format!("invalid letter details_json: {e}")))?;
        let letter_type = LetterType::from_db(&row.letter_type)?;
        let status = LetterStatus::from_db(&row.status)?;
        let subject_kind = LetterSubjectKind::from_db(&row.subject_kind)?;
        Ok(Self {
            id: row.id,
            letter_type,
            warning_level: row.warning_level,
            status,
            semester_id: row.semester_id,
            academic_year_label: row.academic_year_label,
            letter_year: row.letter_year,
            sequence_number: row.sequence_number,
            letter_number: row.letter_number,
            letter_date: row.letter_date.to_jiff(),
            city: row.city,
            subject: row.subject,
            attachment_label: row.attachment_label,
            subject_kind,
            student_id: row.student_id,
            student_user_id: row.student_user_id,
            student_nis_snapshot: row.student_nis_snapshot,
            student_name_snapshot: row.student_name_snapshot,
            classroom_name_snapshot: row.classroom_name_snapshot,
            birth_place_date_snapshot: row.birth_place_date_snapshot,
            parent_name_snapshot: row.parent_name_snapshot,
            recipient_name: row.recipient_name,
            recipient_address: row.recipient_address,
            details,
            body_text: row.body_text,
            incident_id: row.incident_id,
            case_id: row.case_id,
            activity_id: row.activity_id,
            primary_signer_id: row.primary_signer_id,
            secondary_signer_id: row.secondary_signer_id,
            include_student_signature: row.include_student_signature,
            include_parent_signature: row.include_parent_signature,
            use_digital_signature: row.use_digital_signature,
            use_digital_stamp: row.use_digital_stamp,
            letterhead_snapshot: row.letterhead_snapshot,
            signers_snapshot: row.signers_snapshot,
            signed_archive_attachment_id: row.signed_archive_attachment_id,
            issued_at: row.issued_at.map(jiff_sqlx::Timestamp::to_jiff),
            issued_by_user_id: row.issued_by_user_id,
            voided_at: row.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
            voided_by_user_id: row.voided_by_user_id,
            void_reason: row.void_reason,
            notes: row.notes,
            created_by_user_id: row.created_by_user_id,
            updated_by_user_id: row.updated_by_user_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
            subject_count: row.subject_count,
            attachment_count: row.attachment_count,
        })
    }
}
