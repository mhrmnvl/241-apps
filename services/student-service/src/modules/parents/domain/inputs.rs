use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::fields::{
    optional, parse_changed, parse_email, parse_nik, parse_patch, parse_phone,
};
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::models::IncomeRange;
use crate::shared::date::require_date;

pub const MAX_NAME_LEN: usize = 100;
pub const MAX_BIRTH_PLACE_LEN: usize = 100;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateParentInput {
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    #[schema(format = Date)]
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
            nik: parse_nik(&self.nik).map_err(|e| e.at("nik"))?,
            birth_place: validate_required_text(
                &self.birth_place,
                MAX_BIRTH_PLACE_LEN,
                "Tempat lahir",
            )?,
            birth_date: require_date(&self.birth_date)?,
            email: optional(self.email.as_deref(), parse_email).map_err(|e| e.at("email"))?,
            phone: optional(self.phone.as_deref(), parse_phone).map_err(|e| e.at("phone"))?,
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
    #[schema(format = Date)]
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

#[derive(Debug, Clone, Copy)]
pub(crate) struct StoredContact<'a> {
    pub nik: &'a str,
    pub email: Option<&'a str>,
    pub phone: Option<&'a str>,
}

impl UpdateParentInput {
    pub(crate) fn validate(
        self,
        stored: StoredContact<'_>,
    ) -> Result<ValidatedUpdateParent, AppError> {
        let name = self
            .name
            .map(|raw| validate_required_text(&raw, MAX_NAME_LEN, "Nama"))
            .transpose()?;
        let nik = self
            .nik
            .map(|raw| parse_changed(&raw, Some(stored.nik), parse_nik))
            .transpose()
            .map_err(|e| e.at("nik"))?;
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
            email: parse_patch(self.email, stored.email, parse_email).map_err(|e| e.at("email"))?,
            phone: parse_patch(self.phone, stored.phone, parse_phone).map_err(|e| e.at("phone"))?,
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
