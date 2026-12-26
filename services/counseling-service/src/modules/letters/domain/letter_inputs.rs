use std::collections::HashSet;

use jiff::civil::Date;
use serde::Deserialize;
use service_kit::error::AppError;
use service_kit::pagination::SortOrder;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::letters::domain::details::LetterDetailsDto;
use crate::modules::letters::domain::types::{
    LetterSortBy, LetterStatus, LetterSubjectKind, LetterType,
};
use crate::modules::letters::domain::{require_text, trim_opt};

pub(crate) struct ListLettersFilter {
    pub letter_type: Option<LetterType>,
    pub status: Option<LetterStatus>,
    pub student_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub letter_year: Option<i32>,
    pub activity_id: Option<Uuid>,
    pub search: Option<String>,
    pub sort_by: LetterSortBy,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterSubjectInput {
    pub student_id: Option<Uuid>,
    pub name: Option<String>,
    pub class_or_role: Option<String>,
    pub institution: Option<String>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateLetterInput {
    pub letter_type: LetterType,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub letter_date: Date,
    pub city: Option<String>,
    pub subject: String,
    pub attachment_label: Option<String>,
    pub subject_kind: Option<LetterSubjectKind>,
    pub student_id: Option<Uuid>,
    pub subjects: Option<Vec<LetterSubjectInput>>,
    pub recipient_name: Option<String>,
    pub recipient_address: Option<String>,
    pub parent_name: Option<String>,
    pub birth_place_date: Option<String>,
    pub details: LetterDetailsDto,
    #[serde(default)]
    pub body_text: String,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub primary_signer_id: Option<Uuid>,
    pub secondary_signer_id: Option<Uuid>,
    pub include_student_signature: Option<bool>,
    pub include_parent_signature: Option<bool>,
    pub use_digital_signature: Option<bool>,
    pub use_digital_stamp: Option<bool>,
    pub notes: Option<String>,
}

pub(crate) fn validate_dispensation_subjects(
    subject_kind: LetterSubjectKind,
    subjects: Vec<LetterSubjectInput>,
) -> Result<Vec<LetterSubjectInput>, AppError> {
    if subjects.is_empty() || subjects.len() > 100 {
        return Err(AppError::bad_request("SUBJECT_COUNT_OUT_OF_RANGE"));
    }
    let mut seen_students = HashSet::new();
    let mut cleaned = Vec::with_capacity(subjects.len());
    for mut item in subjects {
        item.class_or_role = trim_opt(item.class_or_role, "classOrRole", 100)?;
        item.institution = trim_opt(item.institution, "originInstitution", 200)?;
        match subject_kind {
            LetterSubjectKind::Student => {
                let sid = item
                    .student_id
                    .ok_or_else(|| AppError::bad_request("STUDENT_REQUIRED"))?;
                if !seen_students.insert(sid) {
                    return Err(AppError::bad_request("DUPLICATE_LETTER_SUBJECT"));
                }
                item.name = trim_opt(item.name, "letterSubjectName", 150)?;
            }
            LetterSubjectKind::ExternalPerson => {
                let raw_name = item.name.as_deref().unwrap_or_default();
                item.name = Some(require_text(raw_name, "externalPartyName", Some(150))?);
                item.student_id = None;
            }
        }
        cleaned.push(item);
    }
    Ok(cleaned)
}

impl CreateLetterInput {
    pub(crate) fn validate(mut self) -> Result<(Self, Option<i16>), AppError> {
        self.subject = require_text(&self.subject, "letterSubject", Some(300))?;
        self.city = trim_opt(self.city, "letterCity", 80)?;
        self.attachment_label = trim_opt(self.attachment_label, "attachmentLabel", 100)?;
        self.academic_year_label = trim_opt(self.academic_year_label, "academicYear", 30)?;
        self.recipient_name = trim_opt(self.recipient_name, "recipientName", 200)?;
        self.recipient_address = trim_opt(self.recipient_address, "recipientAddress", 255)?;
        self.parent_name = trim_opt(self.parent_name, "parentName", 150)?;
        self.birth_place_date = trim_opt(self.birth_place_date, "birthPlaceAndDate", 120)?;
        self.body_text = self.body_text.trim().to_owned();
        self.notes = trim_opt(self.notes, "notes", 2000)?;
        let (details, warning_level) = self.details.validate(self.letter_type)?;
        self.details = details;
        let kind = self.subject_kind.unwrap_or(LetterSubjectKind::Student);
        self.subject_kind = Some(kind);
        if self.letter_type == LetterType::Dispensation {
            let list = self.subjects.take().unwrap_or_default();
            self.subjects = Some(validate_dispensation_subjects(kind, list)?);
        } else {
            if kind != LetterSubjectKind::Student {
                return Err(AppError::bad_request("LETTER_SUBJECT_MUST_BE_STUDENT"));
            }
            if self.student_id.is_none() {
                return Err(AppError::bad_request("STUDENT_REQUIRED"));
            }
            if self.subjects.as_ref().is_some_and(|list| !list.is_empty()) {
                return Err(AppError::bad_request("MULTIPLE_SUBJECTS_NOT_ALLOWED"));
            }
        }
        Ok((self, warning_level))
    }
}
