use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::identity_lookup::SchoolProfileRef;

pub const DEFAULT_SETTING_KEY: &str = "default";
pub const DEFAULT_INSTITUTION_CODE: &str = "PPI-MTs";
pub const DEFAULT_CITY: &str = "Bandung";
pub const DEFAULT_ARABIC_INSTITUTION_NAME: &str = "المدرسة الثانوية برساتوان إسلام ٢٤١ الإخلاص";
pub const DEFAULT_INSTITUTION_TITLE: &str = "MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH";
pub const DEFAULT_ADDRESS_LINES: &str = "Bandung, Jawa Barat";
pub const DEFAULT_CLOSING_MOTTO_ARABIC: &str = "اللَّهُ يَأْخُذُ بِأَيْدِيْنَا إِلَى مَا فِيْهِ خَيْرٌ لِلْإِسْلاَمِ وَ الْمُسْلِمِيْن";
pub const DEFAULT_NUMBER_PATTERN: &str = "{seq}/{inst}/{code}/{romanMonth}/{year}";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CorrespondenceSetting {
    pub id: Uuid,
    pub key: String,
    pub institution_code: String,
    pub default_city: String,
    pub arabic_institution_name: String,
    pub institution_title: String,
    pub address_lines: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub accreditation_bar: Option<String>,
    pub logo_storage_key: Option<String>,
    pub stamp_storage_key: Option<String>,
    pub basmalah_storage_key: Option<String>,
    pub closing_motto_arabic: String,
    pub default_number_pattern: String,
    pub updated_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl CorrespondenceSetting {
    pub fn storage_key(&self, slot: SettingAssetSlot) -> Option<&str> {
        match slot {
            SettingAssetSlot::Logo => self.logo_storage_key.as_deref(),
            SettingAssetSlot::Stamp => self.stamp_storage_key.as_deref(),
            SettingAssetSlot::Basmalah => self.basmalah_storage_key.as_deref(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum SettingAssetSlot {
    Logo,
    Stamp,
    Basmalah,
}

impl SettingAssetSlot {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Logo => "logo",
            Self::Stamp => "stamp",
            Self::Basmalah => "basmalah",
        }
    }

    pub const fn snapshot_key(self) -> &'static str {
        match self {
            Self::Logo => "logoStorageKey",
            Self::Stamp => "stampStorageKey",
            Self::Basmalah => "basmalahStorageKey",
        }
    }

    pub fn from_path(raw: &str) -> Result<Self, AppError> {
        match raw {
            "logo" => Ok(Self::Logo),
            "stamp" => Ok(Self::Stamp),
            "basmalah" => Ok(Self::Basmalah),
            _ => Err(AppError::bad_request(
                "Slot aset tidak valid. Gunakan salah satu: logo, stamp, basmalah",
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct BootstrapSettingValues {
    pub institution_code: String,
    pub default_city: String,
    pub arabic_institution_name: String,
    pub institution_title: String,
    pub address_lines: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub accreditation_bar: Option<String>,
    pub closing_motto_arabic: String,
    pub default_number_pattern: String,
}

fn non_blank_clamped(raw: Option<&str>, max_len: usize) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.chars().take(max_len).collect())
}

impl BootstrapSettingValues {
    pub(crate) fn from_school_profile(profile: Option<&SchoolProfileRef>) -> Self {
        let institution_title = profile
            .and_then(|p| non_blank_clamped(Some(p.name.as_str()), 200))
            .unwrap_or_else(|| DEFAULT_INSTITUTION_TITLE.to_owned());
        let address_lines = profile
            .and_then(|p| non_blank_clamped(p.address.as_deref(), 2000))
            .unwrap_or_else(|| DEFAULT_ADDRESS_LINES.to_owned());
        let phone = profile.and_then(|p| non_blank_clamped(p.phone.as_deref(), 40));
        let email = profile.and_then(|p| non_blank_clamped(p.email.as_deref(), 150));
        let accreditation_bar = profile
            .and_then(|p| non_blank_clamped(p.nsm.as_deref(), 250))
            .map(|nsm| format!("NSM: {nsm}"));
        Self {
            institution_code: DEFAULT_INSTITUTION_CODE.to_owned(),
            default_city: DEFAULT_CITY.to_owned(),
            arabic_institution_name: DEFAULT_ARABIC_INSTITUTION_NAME.to_owned(),
            institution_title,
            address_lines,
            phone,
            email,
            accreditation_bar,
            closing_motto_arabic: DEFAULT_CLOSING_MOTTO_ARABIC.to_owned(),
            default_number_pattern: DEFAULT_NUMBER_PATTERN.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingInput {
    pub institution_code: Option<String>,
    pub default_city: Option<String>,
    pub arabic_institution_name: Option<String>,
    pub institution_title: Option<String>,
    pub address_lines: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub phone: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub email: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub accreditation_bar: PatchField<String>,
    pub closing_motto_arabic: Option<String>,
    pub default_number_pattern: Option<String>,
}

fn validate_required_opt(
    raw: Option<String>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_patch_opt(
    field: PatchField<String>,
    label: &str,
    max_len: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > max_len
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(normalized)
}

impl UpdateSettingInput {
    pub fn validate(mut self) -> Result<Self, AppError> {
        self.institution_code = validate_required_opt(self.institution_code, "Kode lembaga", 40)?;
        self.default_city = validate_required_opt(self.default_city, "Kota default", 80)?;
        self.arabic_institution_name =
            validate_required_opt(self.arabic_institution_name, "Nama Arab lembaga", 200)?;
        self.institution_title =
            validate_required_opt(self.institution_title, "Nama lembaga", 200)?;
        self.address_lines = validate_required_opt(self.address_lines, "Alamat", 2000)?;
        self.phone = validate_patch_opt(self.phone, "Telepon", 40)?;
        self.email = validate_patch_opt(self.email, "Email", 150)?;
        self.accreditation_bar =
            validate_patch_opt(self.accreditation_bar, "Baris akreditasi", 255)?;
        self.closing_motto_arabic =
            validate_required_opt(self.closing_motto_arabic, "Motto Arab", 2000)?;
        self.default_number_pattern =
            validate_required_opt(self.default_number_pattern, "Pola nomor surat", 120)?;
        Ok(self)
    }
}
