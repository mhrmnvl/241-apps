use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::settings::domain::SettingAssetSlot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OutgoingLetterStatus {
    Draft,
    Reserved,
    Issued,
    Void,
}

impl OutgoingLetterStatus {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Reserved => "RESERVED",
            Self::Issued => "ISSUED",
            Self::Void => "VOID",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "DRAFT" => Ok(Self::Draft),
            "RESERVED" => Ok(Self::Reserved),
            "ISSUED" => Ok(Self::Issued),
            "VOID" => Ok(Self::Void),
            other => Err(AppError::internal(format!(
                "Nilai status surat keluar tidak dikenal di database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OutgoingLetterMode {
    #[default]
    Composed,
    ExternalUpload,
    ReservedOnly,
}

impl OutgoingLetterMode {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Composed => "COMPOSED",
            Self::ExternalUpload => "EXTERNAL_UPLOAD",
            Self::ReservedOnly => "RESERVED_ONLY",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "COMPOSED" => Ok(Self::Composed),
            "EXTERNAL_UPLOAD" => Ok(Self::ExternalUpload),
            "RESERVED_ONLY" => Ok(Self::ReservedOnly),
            other => Err(AppError::internal(format!(
                "Nilai mode surat keluar tidak dikenal di database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CreateOutgoingLetterMode {
    #[default]
    Composed,
    ExternalUpload,
}

impl CreateOutgoingLetterMode {
    pub const fn into_mode(self) -> OutgoingLetterMode {
        match self {
            Self::Composed => OutgoingLetterMode::Composed,
            Self::ExternalUpload => OutgoingLetterMode::ExternalUpload,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum OutgoingLetterSortBy {
    #[default]
    LetterDate,
    LetterNumber,
    CreatedAt,
}

impl OutgoingLetterSortBy {
    pub const fn as_sql(self) -> &'static str {
        match self {
            Self::LetterDate => "letter_date",
            Self::LetterNumber => "letter_number",
            Self::CreatedAt => "created_at",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum SnapshotAssetSlot {
    Logo,
    Stamp,
    Basmalah,
    Signature,
}

impl SnapshotAssetSlot {
    pub fn from_path(raw: &str) -> Result<Self, AppError> {
        match raw {
            "logo" => Ok(Self::Logo),
            "stamp" => Ok(Self::Stamp),
            "basmalah" => Ok(Self::Basmalah),
            "signature" => Ok(Self::Signature),
            _ => Err(AppError::bad_request(
                "Slot aset surat tidak valid. Gunakan salah satu: logo, stamp, basmalah, signature",
            )),
        }
    }

    pub const fn as_setting_slot(self) -> Option<SettingAssetSlot> {
        match self {
            Self::Logo => Some(SettingAssetSlot::Logo),
            Self::Stamp => Some(SettingAssetSlot::Stamp),
            Self::Basmalah => Some(SettingAssetSlot::Basmalah),
            Self::Signature => None,
        }
    }
}
