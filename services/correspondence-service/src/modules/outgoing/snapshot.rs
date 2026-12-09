use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::outgoing::domain::SnapshotAssetSlot;
use crate::modules::settings::domain::CorrespondenceSetting;
use crate::modules::signers::domain::CorrespondenceSigner;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LetterheadSnapshot {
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
}

impl LetterheadSnapshot {
    #[must_use]
    pub fn from_setting(setting: &CorrespondenceSetting) -> Self {
        Self {
            institution_code: setting.institution_code.clone(),
            default_city: setting.default_city.clone(),
            arabic_institution_name: setting.arabic_institution_name.clone(),
            institution_title: setting.institution_title.clone(),
            address_lines: setting.address_lines.clone(),
            phone: setting.phone.clone(),
            email: setting.email.clone(),
            accreditation_bar: setting.accreditation_bar.clone(),
            logo_storage_key: setting.logo_storage_key.clone(),
            stamp_storage_key: setting.stamp_storage_key.clone(),
            basmalah_storage_key: setting.basmalah_storage_key.clone(),
            closing_motto_arabic: setting.closing_motto_arabic.clone(),
        }
    }

    #[must_use]
    pub fn storage_key(&self, slot: SnapshotAssetSlot) -> Option<&str> {
        match slot {
            SnapshotAssetSlot::Logo => self.logo_storage_key.as_deref(),
            SnapshotAssetSlot::Stamp => self.stamp_storage_key.as_deref(),
            SnapshotAssetSlot::Basmalah => self.basmalah_storage_key.as_deref(),
            SnapshotAssetSlot::Signature => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignerSnapshot {
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub signature_storage_key: Option<String>,
}

impl SignerSnapshot {
    #[must_use]
    pub fn from_signer(signer: &CorrespondenceSigner) -> Self {
        Self {
            name: signer.name.clone(),
            title: signer.title.clone(),
            nip: signer.nip.clone(),
            signature_storage_key: signer.signature_storage_key.clone(),
        }
    }
}

pub(crate) fn parse_optional_letterhead_snapshot(
    val: Option<serde_json::Value>,
) -> Result<Option<LetterheadSnapshot>, AppError> {
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(other) => serde_json::from_value(other)
            .map(Some)
            .map_err(|err| AppError::internal(format!("Snapshot kop surat tidak valid: {err}"))),
    }
}

pub(crate) fn parse_optional_signer_snapshot(
    val: Option<serde_json::Value>,
) -> Result<Option<SignerSnapshot>, AppError> {
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(other) => serde_json::from_value(other).map(Some).map_err(|err| {
            AppError::internal(format!("Snapshot penandatangan tidak valid: {err}"))
        }),
    }
}
