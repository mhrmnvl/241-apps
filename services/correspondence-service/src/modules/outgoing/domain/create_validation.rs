use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::text::optional_text;

use crate::modules::categories::domain::{LetterLayoutType, validate_year};
use crate::modules::outgoing::domain::enums::OutgoingLetterMode;
use crate::modules::outgoing::domain::inputs::{
    CreateOutgoingLetterInput, ReserveOutgoingLetterInput,
};
use crate::modules::outgoing::domain::models::resolve_letter_date;
use crate::modules::outgoing::domain::validated::{
    ValidatedCreateOutgoing, ValidatedReserveOutgoing,
};
use crate::modules::outgoing::domain::validation::{
    decree_sections_required_err, optional_trimmed_notes, require_trimmed,
};
use crate::shared::decree::{DecreeSections, validate_decree_sections};
use crate::shared::hijri::format_hijri_date;
use crate::shared::html_sanitizer::sanitize_optional_html;

fn resolve_create_decree_sections(
    layout_type: LetterLayoutType,
    mode: OutgoingLetterMode,
    issue_immediately: bool,
    raw: Option<DecreeSections>,
) -> Result<Option<DecreeSections>, AppError> {
    match (layout_type, mode, raw) {
        (LetterLayoutType::Decree, _, Some(sections)) => {
            Ok(Some(validate_decree_sections(&sections)?))
        }
        (LetterLayoutType::Decree, OutgoingLetterMode::Composed, None) if issue_immediately => {
            Err(decree_sections_required_err())
        }
        _ => Ok(None),
    }
}

fn resolve_city(raw: Option<String>, default_city: &str) -> Result<String, AppError> {
    match raw {
        Some(value) => require_trimmed(&value, "letterCity", 80),
        None => Ok(default_city.to_owned()),
    }
}

fn resolve_date_and_hijri(
    requested_date: Option<Date>,
    requested_hijri: Option<String>,
    now: Timestamp,
    tz: &TimeZone,
) -> Result<(Date, i32, Option<String>), AppError> {
    let letter_date = resolve_letter_date(requested_date, now, tz);
    let letter_year = validate_year(i32::from(letter_date.year()))?;
    let hijri_date_text =
        optional_text(requested_hijri, "hijriDate", 80)?.or_else(|| format_hijri_date(letter_date));
    Ok((letter_date, letter_year, hijri_date_text))
}

impl CreateOutgoingLetterInput {
    pub(crate) fn validate(
        self,
        default_layout: LetterLayoutType,
        default_city: &str,
        now: Timestamp,
        tz: &TimeZone,
    ) -> Result<ValidatedCreateOutgoing, AppError> {
        let mode = self.mode.unwrap_or_default().into_mode();
        let layout_type = self.layout_type.unwrap_or(default_layout);
        let (letter_date, letter_year, hijri_date_text) =
            resolve_date_and_hijri(self.letter_date, self.hijri_date_text, now, tz)?;
        let city = resolve_city(self.city, default_city)?;
        let subject = require_trimmed(self.subject.as_deref().unwrap_or(""), "letterSubject", 300)?;
        let attachment_label = match self.attachment_label {
            Some(raw) => require_trimmed(&raw, "attachmentLabel", 100)?,
            None => "-".to_owned(),
        };
        let issue_immediately = self.issue_immediately.unwrap_or(false);
        let decree_sections = resolve_create_decree_sections(
            layout_type,
            mode,
            issue_immediately,
            self.decree_sections,
        )?;
        Ok(ValidatedCreateOutgoing {
            category_id: self.category_id,
            template_id: self.template_id,
            mode,
            layout_type,
            letter_date,
            letter_year,
            hijri_date_text,
            city,
            subject,
            recipient_summary: optional_text(self.recipient_summary, "recipientSummary", 255)?,
            attachment_label,
            show_recipient_block: self.show_recipient_block.unwrap_or(true),
            recipient_html: sanitize_optional_html(self.recipient_html.as_deref()),
            show_basmalah: self.show_basmalah.unwrap_or(false),
            show_hijri_date: self.show_hijri_date.unwrap_or(true),
            show_closing_motto: self.show_closing_motto.unwrap_or(true),
            body_html: sanitize_optional_html(self.body_html.as_deref()),
            decree_sections,
            has_appendix: self.has_appendix.unwrap_or(false),
            appendix_title: optional_text(self.appendix_title, "attachmentTitle", 255)?,
            appendix_html: sanitize_optional_html(self.appendix_html.as_deref()),
            signer_id: self.signer_id,
            use_digital_signature: self.use_digital_signature.unwrap_or(false),
            use_digital_stamp: self.use_digital_stamp.unwrap_or(false),
            subject_entity_type: optional_text(self.subject_entity_type, "entityType", 20)?,
            subject_entity_id: self.subject_entity_id,
            notes: optional_trimmed_notes(self.notes),
            issue_immediately,
        })
    }
}

impl ReserveOutgoingLetterInput {
    pub(crate) fn validate(
        self,
        default_layout: LetterLayoutType,
        default_city: &str,
        now: Timestamp,
        tz: &TimeZone,
    ) -> Result<ValidatedReserveOutgoing, AppError> {
        let (letter_date, letter_year, hijri_date_text) =
            resolve_date_and_hijri(self.letter_date, self.hijri_date_text, now, tz)?;
        let city = resolve_city(self.city, default_city)?;
        let subject = self.subject.map_or_default(|raw| raw.trim().to_owned());
        if subject.chars().count() > 300 {
            return Err(AppError::bad_request("FIELD_TOO_LONG")
                .with("field", "letterSubject")
                .with("max", 300));
        }
        Ok(ValidatedReserveOutgoing {
            category_id: self.category_id,
            mode: self.mode.unwrap_or(OutgoingLetterMode::ReservedOnly),
            layout_type: self.layout_type.unwrap_or(default_layout),
            letter_date,
            letter_year,
            hijri_date_text,
            city,
            subject,
            recipient_summary: optional_text(self.recipient_summary, "recipientSummary", 255)?,
            notes: optional_trimmed_notes(self.notes),
        })
    }
}
