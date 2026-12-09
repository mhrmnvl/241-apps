use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::letters::domain::types::{LetterType, SignerRoleSlot};
use crate::modules::letters::domain::{normalize_patch_text, require_text, trim_opt};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLetterSettingsInput {
    pub institution_code: String,
    pub academic_year_code: String,
    pub number_pattern: String,
    pub default_city: String,
    pub arabic_institution_name: String,
    pub institution_title: String,
    pub address_lines: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub accreditation_bar: Option<String>,
    pub closing_motto_arabic: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLetterCounterInput {
    pub letter_type: LetterType,
    pub year: i32,
    pub last_number: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSignerInput {
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub role_slot: SignerRoleSlot,
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSignerInput {
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub employee_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub user_id: PatchField<Uuid>,
    pub name: Option<String>,
    pub title: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub nip: PatchField<String>,
    pub role_slot: Option<SignerRoleSlot>,
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
}

impl UpdateLetterSettingsInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.institution_code = require_text(&self.institution_code, "Kode lembaga", Some(40))?;
        self.academic_year_code =
            require_text(&self.academic_year_code, "Kode tahun ajaran", Some(20))?;
        self.number_pattern = require_text(&self.number_pattern, "Pola nomor surat", Some(120))?;
        if !self.number_pattern.contains("{seq}") {
            return Err(AppError::bad_request(
                "Pola nomor surat wajib mengandung placeholder {seq}",
            ));
        }
        self.default_city = require_text(&self.default_city, "Kota default", Some(80))?;
        self.arabic_institution_name = require_text(
            &self.arabic_institution_name,
            "Nama Arab madrasah",
            Some(200),
        )?;
        self.institution_title =
            require_text(&self.institution_title, "Judul kop surat", Some(200))?;
        self.address_lines = require_text(&self.address_lines, "Alamat kop surat", Some(1000))?;
        self.phone = trim_opt(self.phone, "Telepon", 40)?;
        self.email = trim_opt(self.email, "Email", 150)?;
        self.accreditation_bar = trim_opt(self.accreditation_bar, "Baris akreditasi", 255)?;
        self.closing_motto_arabic =
            require_text(&self.closing_motto_arabic, "Motto penutup Arab", Some(1000))?;
        Ok(self)
    }
}

impl UpdateLetterCounterInput {
    pub(crate) fn validate(self) -> Result<Self, AppError> {
        if !(2000..=2100).contains(&self.year) {
            return Err(AppError::bad_request("Tahun counter surat tidak valid"));
        }
        if self.last_number < 0 {
            return Err(AppError::bad_request(
                "Nomor urut counter tidak boleh negatif",
            ));
        }
        Ok(self)
    }
}

impl CreateSignerInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.name = require_text(&self.name, "Nama penandatangan", Some(150))?;
        self.title = require_text(&self.title, "Jabatan penandatangan", Some(150))?;
        self.nip = trim_opt(self.nip, "NIP", 50)?;
        Ok(self)
    }
}

impl UpdateSignerInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(require_text(&raw, "Nama penandatangan", Some(150))?);
        }
        if let Some(raw) = self.title {
            self.title = Some(require_text(&raw, "Jabatan penandatangan", Some(150))?);
        }
        self.nip = normalize_patch_text(self.nip, "NIP", 50)?;
        Ok(self)
    }
}
