use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::models::IncomeRange;
use crate::shared::date::require_date;

pub const MAX_NAME_LEN: usize = 100;
pub const MAX_NIK_LEN: usize = 16;
pub const MAX_BIRTH_PLACE_LEN: usize = 100;
pub const MAX_EMAIL_LEN: usize = 255;
pub const MAX_PHONE_LEN: usize = 15;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateParentInput {
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    pub occupation_id: Uuid,
    #[serde(default)]
    pub education_id: Option<Uuid>,
    #[serde(default)]
    pub income: Option<IncomeRange>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateParent {
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub occupation_id: Uuid,
    pub education_id: Option<Uuid>,
    pub income: Option<IncomeRange>,
}

impl CreateParentInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateParent, AppError> {
        Ok(ValidatedCreateParent {
            name: validate_required_text(&self.name, MAX_NAME_LEN, "Nama")?,
            nik: validate_required_text(&self.nik, MAX_NIK_LEN, "nik")?,
            birth_place: validate_required_text(
                &self.birth_place,
                MAX_BIRTH_PLACE_LEN,
                "Tempat lahir",
            )?,
            birth_date: require_date(&self.birth_date)?,
            email: validate_optional_text(self.email, MAX_EMAIL_LEN, "Email")?,
            phone: validate_optional_text(self.phone, MAX_PHONE_LEN, "phone")?,
            occupation_id: self.occupation_id,
            education_id: self.education_id,
            income: self.income,
        })
    }
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateParentInput {
    pub name: Option<String>,
    pub nik: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub email: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub phone: PatchField<String>,
    pub occupation_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub education_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<IncomeRange>)]
    pub income: PatchField<IncomeRange>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateParent {
    pub name: Option<String>,
    pub nik: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<Date>,
    pub email: PatchField<String>,
    pub phone: PatchField<String>,
    pub occupation_id: Option<Uuid>,
    pub education_id: PatchField<Uuid>,
    pub income: PatchField<IncomeRange>,
}

impl UpdateParentInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateParent, AppError> {
        let name = self
            .name
            .map(|raw| validate_required_text(&raw, MAX_NAME_LEN, "Nama"))
            .transpose()?;
        let nik = self
            .nik
            .map(|raw| validate_required_text(&raw, MAX_NIK_LEN, "nik"))
            .transpose()?;
        let birth_place = self
            .birth_place
            .map(|raw| validate_required_text(&raw, MAX_BIRTH_PLACE_LEN, "Tempat lahir"))
            .transpose()?;
        let birth_date = self.birth_date.map(|raw| require_date(&raw)).transpose()?;
        Ok(ValidatedUpdateParent {
            name,
            nik,
            birth_place,
            birth_date,
            email: validate_patch_text(self.email, MAX_EMAIL_LEN, "Email")?,
            phone: validate_patch_text(self.phone, MAX_PHONE_LEN, "phone")?,
            occupation_id: self.occupation_id,
            education_id: self.education_id,
            income: self.income,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListParentsFilter {
    pub search: Option<String>,
    pub search_personal: bool,
    pub occupation_id: Option<Uuid>,
}

fn validate_required_text(raw: &str, max: usize, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 || len > max {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("min", 1)
            .with("field", label)
            .with("max", max));
    }
    Ok(trimmed.to_owned())
}

fn validate_optional_text(
    raw: Option<String>,
    max: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    match raw {
        None => Ok(None),
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > max {
                return Err(AppError::bad_request("FIELD_TOO_LONG")
                    .with("field", label)
                    .with("max", max));
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn validate_patch_text(
    field: PatchField<String>,
    max: usize,
    label: &str,
) -> Result<PatchField<String>, AppError> {
    match field.normalize() {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(value) => {
            if value.chars().count() > max {
                return Err(AppError::bad_request("FIELD_TOO_LONG")
                    .with("field", label)
                    .with("max", max));
            }
            Ok(PatchField::Set(value))
        }
    }
}
