use chrono::{Datelike, NaiveDate};
use platform_core::error::AppError;
use platform_core::patch::PatchField;

use crate::modules::categories::domain::{LetterLayoutType, validate_year};
use crate::modules::outgoing::domain::enums::{OutgoingLetterMode, OutgoingLetterStatus};
use crate::modules::outgoing::domain::inputs::UpdateOutgoingLetterInput;
use crate::modules::outgoing::domain::models::OutgoingLetter;
use crate::modules::outgoing::domain::validated::ValidatedUpdateOutgoing;
use crate::modules::outgoing::domain::validation::{
    require_trimmed, sanitize_patch_html, validate_patch_text,
};
use crate::shared::decree::{DecreeSections, validate_decree_sections};
use crate::shared::hijri::format_hijri_date;

fn resolve_update_hijri(
    existing_date: NaiveDate,
    requested_date: Option<NaiveDate>,
    patch: PatchField<String>,
) -> Result<PatchField<String>, AppError> {
    if !matches!(patch, PatchField::Unchanged) {
        return validate_patch_text(patch, "Tanggal Hijriah", 80);
    }
    if let Some(new_date) = requested_date
        && new_date != existing_date
    {
        return Ok(match format_hijri_date(new_date) {
            Some(text) => PatchField::Set(text),
            None => PatchField::Clear,
        });
    }
    Ok(PatchField::Unchanged)
}

fn resolve_update_decree(
    existing_layout: LetterLayoutType,
    next_layout_opt: Option<LetterLayoutType>,
    patch: PatchField<DecreeSections>,
) -> Result<PatchField<DecreeSections>, AppError> {
    let next_layout = next_layout_opt.unwrap_or(existing_layout);
    match patch {
        PatchField::Set(sections) => {
            let valid = validate_decree_sections(&sections)?;
            if next_layout == LetterLayoutType::Decree {
                Ok(PatchField::Set(valid))
            } else {
                Ok(PatchField::Clear)
            }
        }
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Unchanged if next_layout_opt == Some(LetterLayoutType::FormalLetter) => {
            Ok(PatchField::Clear)
        }
        PatchField::Unchanged => Ok(PatchField::Unchanged),
    }
}

fn validate_update_locks(
    existing: &OutgoingLetter,
    input: &UpdateOutgoingLetterInput,
) -> Result<(), AppError> {
    if matches!(
        existing.status,
        OutgoingLetterStatus::Issued | OutgoingLetterStatus::Void
    ) {
        return Err(AppError::conflict(
            "LETTER_IMMUTABLE",
            "Surat yang sudah diterbitkan atau dibatalkan tidak dapat diubah",
        ));
    }
    if existing.status == OutgoingLetterStatus::Reserved {
        if input
            .category_id
            .is_some_and(|cid| cid != existing.category_id)
        {
            return Err(AppError::conflict(
                "LETTER_CATEGORY_LOCKED",
                "Kategori surat tidak dapat diubah setelah nomor dipesan",
            ));
        }
        if input
            .letter_date
            .is_some_and(|date| date.year() != existing.letter_year)
        {
            return Err(AppError::conflict(
                "LETTER_YEAR_LOCKED",
                "Tahun surat tidak dapat diubah setelah nomor dipesan",
            ));
        }
    }
    if input.mode == Some(OutgoingLetterMode::ReservedOnly)
        && existing.mode != OutgoingLetterMode::ReservedOnly
    {
        return Err(AppError::bad_request_code(
            "LETTER_MODE_INVALID",
            "Mode surat tidak dapat diubah menjadi RESERVED_ONLY",
        ));
    }
    Ok(())
}

fn validate_update_subject(
    status: OutgoingLetterStatus,
    raw: Option<String>,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    if status == OutgoingLetterStatus::Draft {
        return Ok(Some(require_trimmed(&value, "Perihal surat", 300)?));
    }
    let trimmed = value.trim();
    if trimmed.chars().count() > 300 {
        return Err(AppError::bad_request("Perihal surat maksimal 300 karakter"));
    }
    Ok(Some(trimmed.to_owned()))
}

fn resolve_update_dates(
    existing_date: NaiveDate,
    requested_date: Option<NaiveDate>,
    hijri_patch: PatchField<String>,
) -> Result<(Option<i32>, PatchField<String>), AppError> {
    let letter_year = requested_date
        .map(|date| validate_year(date.year()))
        .transpose()?;
    let hijri = resolve_update_hijri(existing_date, requested_date, hijri_patch)?;
    Ok((letter_year, hijri))
}

impl UpdateOutgoingLetterInput {
    pub(crate) fn validate(
        self,
        existing: &OutgoingLetter,
    ) -> Result<ValidatedUpdateOutgoing, AppError> {
        validate_update_locks(existing, &self)?;
        let (letter_year, hijri_date_text) =
            resolve_update_dates(existing.letter_date, self.letter_date, self.hijri_date_text)?;
        let city = self
            .city
            .map(|raw| require_trimmed(&raw, "Kota", 80))
            .transpose()?;
        let subject = validate_update_subject(existing.status, self.subject)?;
        let attachment_label = self
            .attachment_label
            .map(|raw| require_trimmed(&raw, "Label lampiran", 100))
            .transpose()?;
        let decree_sections =
            resolve_update_decree(existing.layout_type, self.layout_type, self.decree_sections)?;
        Ok(ValidatedUpdateOutgoing {
            category_id: self.category_id,
            template_id: self.template_id,
            mode: self.mode,
            layout_type: self.layout_type,
            letter_date: self.letter_date,
            letter_year,
            hijri_date_text,
            city,
            subject,
            recipient_summary: validate_patch_text(
                self.recipient_summary,
                "Ringkasan penerima",
                255,
            )?,
            attachment_label,
            show_recipient_block: self.show_recipient_block,
            recipient_html: sanitize_patch_html(self.recipient_html),
            show_basmalah: self.show_basmalah,
            show_hijri_date: self.show_hijri_date,
            show_closing_motto: self.show_closing_motto,
            body_html: sanitize_patch_html(self.body_html),
            decree_sections,
            has_appendix: self.has_appendix,
            appendix_title: validate_patch_text(self.appendix_title, "Judul lampiran", 255)?,
            appendix_html: sanitize_patch_html(self.appendix_html),
            signer_id: self.signer_id,
            use_digital_signature: self.use_digital_signature,
            use_digital_stamp: self.use_digital_stamp,
            subject_entity_type: validate_patch_text(self.subject_entity_type, "Tipe entitas", 20)?,
            subject_entity_id: self.subject_entity_id,
            notes: self.notes.normalize(),
        })
    }
}
