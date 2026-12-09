use platform_core::error::AppError;
use platform_core::patch::PatchField;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::templates::domain::inputs::{
    CreateTemplateInput, UpdateTemplateInput, ValidatedCreateTemplate,
};
use crate::shared::decree::{DecreeSections, validate_decree_sections};
use crate::shared::html_sanitizer::{sanitize_html, sanitize_optional_html};

fn decree_sections_required_err() -> AppError {
    AppError::bad_request_code(
        "DECREE_SECTIONS_INVALID",
        "Struktur Surat Keputusan wajib diisi untuk layout DECREE",
    )
}

fn require_trimmed(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn optional_trimmed(
    raw: Option<String>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn sanitize_patch_html(field: PatchField<String>) -> PatchField<String> {
    match field {
        PatchField::Unchanged => PatchField::Unchanged,
        PatchField::Clear => PatchField::Clear,
        PatchField::Set(raw) => PatchField::Set(sanitize_html(&raw)),
    }
}

fn validate_patch_title(field: PatchField<String>) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > 255
    {
        return Err(AppError::bad_request(
            "Judul lampiran maksimal 255 karakter",
        ));
    }
    Ok(normalized)
}

fn resolve_update_decree_sections(
    existing_layout: LetterLayoutType,
    existing_sections: Option<&DecreeSections>,
    next_layout: Option<LetterLayoutType>,
    patch: &PatchField<DecreeSections>,
) -> Result<PatchField<DecreeSections>, AppError> {
    match next_layout.unwrap_or(existing_layout) {
        LetterLayoutType::Decree => match patch {
            PatchField::Set(sections) => Ok(PatchField::Set(validate_decree_sections(sections)?)),
            PatchField::Clear => Err(decree_sections_required_err()),
            PatchField::Unchanged if next_layout == Some(LetterLayoutType::Decree) => {
                let current = existing_sections.ok_or_else(decree_sections_required_err)?;
                Ok(PatchField::Set(validate_decree_sections(current)?))
            }
            PatchField::Unchanged => Ok(PatchField::Unchanged),
        },
        LetterLayoutType::FormalLetter => {
            if next_layout == Some(LetterLayoutType::FormalLetter) || patch.is_changed() {
                Ok(PatchField::Clear)
            } else {
                Ok(PatchField::Unchanged)
            }
        }
    }
}

impl CreateTemplateInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateTemplate, AppError> {
        let name = require_trimmed(&self.name, "Nama template", 150)?;
        let default_subject = require_trimmed(&self.default_subject, "Perihal default", 255)?;
        let default_attachment_label = match self.default_attachment_label {
            Some(raw) => require_trimmed(&raw, "Label lampiran", 100)?,
            None => "-".to_owned(),
        };
        let decree_sections = match self.layout_type {
            LetterLayoutType::Decree => {
                let raw = self
                    .decree_sections
                    .as_ref()
                    .ok_or_else(decree_sections_required_err)?;
                Some(validate_decree_sections(raw)?)
            }
            LetterLayoutType::FormalLetter => None,
        };
        let appendix_title = optional_trimmed(self.appendix_title, "Judul lampiran", 255)?;
        Ok(ValidatedCreateTemplate {
            category_id: self.category_id,
            name,
            layout_type: self.layout_type,
            entity_source: self.entity_source.unwrap_or_default(),
            default_subject,
            default_attachment_label,
            show_recipient_block: self.show_recipient_block.unwrap_or(true),
            default_recipient_html: sanitize_optional_html(self.default_recipient_html.as_deref()),
            show_basmalah: self.show_basmalah.unwrap_or(false),
            show_hijri_date: self.show_hijri_date.unwrap_or(true),
            show_closing_motto: self.show_closing_motto.unwrap_or(true),
            body_html: sanitize_html(self.body_html.as_deref().unwrap_or("")),
            decree_sections,
            has_appendix: self.has_appendix.unwrap_or(false),
            appendix_title,
            appendix_html: sanitize_optional_html(self.appendix_html.as_deref()),
            is_active: self.is_active.unwrap_or(true),
        })
    }
}

impl UpdateTemplateInput {
    pub(crate) fn validate(
        mut self,
        existing_layout: LetterLayoutType,
        existing_sections: Option<&DecreeSections>,
    ) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(require_trimmed(&raw, "Nama template", 150)?);
        }
        if let Some(raw) = self.default_subject {
            self.default_subject = Some(require_trimmed(&raw, "Perihal default", 255)?);
        }
        if let Some(raw) = self.default_attachment_label {
            self.default_attachment_label = Some(require_trimmed(&raw, "Label lampiran", 100)?);
        }
        self.default_recipient_html = sanitize_patch_html(self.default_recipient_html);
        self.body_html = self.body_html.map(|raw| sanitize_html(&raw));
        self.decree_sections = resolve_update_decree_sections(
            existing_layout,
            existing_sections,
            self.layout_type,
            &self.decree_sections,
        )?;
        self.appendix_title = validate_patch_title(self.appendix_title)?;
        self.appendix_html = sanitize_patch_html(self.appendix_html);
        Ok(self)
    }
}
