use jiff::Timestamp;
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
            _ => Err(AppError::bad_request("INVALID_LETTER_ASSET")),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct BootstrapSettingValues {
    pub institution_code: String,
    pub default_city: String,
    pub arabic_institution_name: String,
    pub institution_title: String,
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
    pub(crate) fn from_school_profile(school: &SchoolProfileRef) -> Self {
        let institution_title = school.name.trim().chars().take(200).collect();
        let accreditation_bar =
            non_blank_clamped(school.nsm.as_deref(), 250).map(|nsm| format!("NSM: {nsm}"));
        Self {
            institution_code: DEFAULT_INSTITUTION_CODE.to_owned(),
            default_city: DEFAULT_CITY.to_owned(),
            arabic_institution_name: DEFAULT_ARABIC_INSTITUTION_NAME.to_owned(),
            institution_title,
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
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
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
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(normalized)
}

impl UpdateSettingInput {
    pub fn validate(mut self) -> Result<Self, AppError> {
        self.institution_code =
            validate_required_opt(self.institution_code, "institutionCode", 40)?;
        self.default_city = validate_required_opt(self.default_city, "defaultCity", 80)?;
        self.arabic_institution_name =
            validate_required_opt(self.arabic_institution_name, "arabicInstitutionName", 200)?;
        self.institution_title =
            validate_required_opt(self.institution_title, "institutionName", 200)?;
        self.accreditation_bar =
            validate_patch_opt(self.accreditation_bar, "accreditationLine", 255)?;
        self.closing_motto_arabic =
            validate_required_opt(self.closing_motto_arabic, "arabicMotto", 2000)?;
        self.default_number_pattern =
            validate_required_opt(self.default_number_pattern, "numberPattern", 120)?;
        Ok(self)
    }
}
