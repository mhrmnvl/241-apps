use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::letters::domain::details::LetterDetailsDto;
use crate::modules::letters::domain::letter_inputs::LetterSubjectInput;
use crate::modules::letters::domain::types::{LetterSubjectKind, LetterType};
use crate::modules::letters::domain::{normalize_patch_text, require_text, trim_opt};

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLetterInput {
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub semester_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub academic_year_label: PatchField<String>,
    pub letter_date: Option<NaiveDate>,
    pub city: Option<String>,
    pub subject: Option<String>,
    pub attachment_label: Option<String>,
    pub subject_kind: Option<LetterSubjectKind>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub student_id: PatchField<Uuid>,
    pub subjects: Option<Vec<LetterSubjectInput>>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub recipient_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub recipient_address: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub parent_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub birth_place_date: PatchField<String>,
    pub details: Option<LetterDetailsDto>,
    pub body_text: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub incident_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub case_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub activity_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub primary_signer_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub secondary_signer_id: PatchField<Uuid>,
    pub include_student_signature: Option<bool>,
    pub include_parent_signature: Option<bool>,
    pub use_digital_signature: Option<bool>,
    pub use_digital_stamp: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VoidLetterInput {
    pub void_reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LinkEvidenceInput {
    pub incident_evidence_id: Uuid,
    pub label: Option<String>,
    pub include_in_print: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLetterAttachmentInput {
    pub label: Option<String>,
    pub include_in_print: Option<bool>,
    pub sort_order: Option<i32>,
}

impl UpdateLetterInput {
    pub(crate) fn validate(
        mut self,
        letter_type: LetterType,
    ) -> Result<(Self, Option<i16>), AppError> {
        if let Some(raw) = self.city {
            self.city = Some(require_text(&raw, "Kota surat", Some(80))?);
        }
        if let Some(raw) = self.subject {
            self.subject = Some(require_text(&raw, "Perihal surat", Some(300))?);
        }
        if let Some(raw) = self.attachment_label {
            self.attachment_label = Some(require_text(&raw, "Label lampiran", Some(100))?);
        }
        self.academic_year_label =
            normalize_patch_text(self.academic_year_label, "Tahun ajaran", 30)?;
        self.recipient_name = normalize_patch_text(self.recipient_name, "Nama penerima", 200)?;
        self.recipient_address =
            normalize_patch_text(self.recipient_address, "Alamat penerima", 255)?;
        self.parent_name = normalize_patch_text(self.parent_name, "Nama orang tua/wali", 150)?;
        self.birth_place_date =
            normalize_patch_text(self.birth_place_date, "Tempat tanggal lahir", 120)?;
        self.notes = normalize_patch_text(self.notes, "Catatan", 2000)?;
        if let Some(body) = self.body_text {
            self.body_text = Some(body.trim().to_owned());
        }
        let mut warning_level = None;
        if let Some(details) = self.details {
            let (validated, wl) = details.validate(letter_type)?;
            self.details = Some(validated);
            warning_level = wl;
        }
        Ok((self, warning_level))
    }
}

impl VoidLetterInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.void_reason = require_text(&self.void_reason, "Alasan pembatalan", Some(300))?;
        Ok(self)
    }
}

impl LinkEvidenceInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.label = trim_opt(self.label, "Label lampiran", 200)?;
        Ok(self)
    }
}

impl UpdateLetterAttachmentInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.label {
            self.label = Some(require_text(&raw, "Label lampiran", Some(200))?);
        }
        Ok(self)
    }
}
