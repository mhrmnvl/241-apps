use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CorrespondenceSigner {
    pub id: Uuid,
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub signature_storage_key: Option<String>,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSignerInput {
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateSigner {
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub is_default: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSignerInput {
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
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
}

pub fn assert_default_requires_active(is_default: bool, is_active: bool) -> Result<(), AppError> {
    if is_default && !is_active {
        return Err(AppError::bad_request_code(
            "SIGNER_INACTIVE_DEFAULT",
            "Penandatangan tidak aktif tidak dapat dijadikan default",
        ));
    }
    Ok(())
}

pub fn resolve_signer_flags(
    current_is_default: bool,
    current_is_active: bool,
    req_is_default: Option<bool>,
    req_is_active: Option<bool>,
) -> Result<(bool, bool), AppError> {
    let next_is_active = req_is_active.unwrap_or(current_is_active);
    let next_is_default =
        if req_is_active == Some(false) && current_is_default && req_is_default.is_none() {
            false
        } else {
            req_is_default.unwrap_or(current_is_default)
        };
    assert_default_requires_active(next_is_default, next_is_active)?;
    Ok((next_is_default, next_is_active))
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

fn trim_optional_nip(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > 50 {
        return Err(AppError::bad_request("NIP maksimal 50 karakter"));
    }
    Ok(Some(trimmed.to_owned()))
}

impl CreateSignerInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateSigner, AppError> {
        let name = require_trimmed(&self.name, "Nama penandatangan", 150)?;
        let title = require_trimmed(&self.title, "Jabatan penandatangan", 150)?;
        let nip = trim_optional_nip(self.nip)?;
        let is_default = self.is_default.unwrap_or(false);
        let is_active = self.is_active.unwrap_or(true);
        assert_default_requires_active(is_default, is_active)?;
        Ok(ValidatedCreateSigner {
            employee_id: self.employee_id,
            user_id: self.user_id,
            name,
            title,
            nip,
            is_default,
            is_active,
        })
    }
}

impl UpdateSignerInput {
    pub fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(require_trimmed(&raw, "Nama penandatangan", 150)?);
        }
        if let Some(raw) = self.title {
            self.title = Some(require_trimmed(&raw, "Jabatan penandatangan", 150)?);
        }
        self.nip = self.nip.normalize();
        if let PatchField::Set(ref value) = self.nip
            && value.chars().count() > 50
        {
            return Err(AppError::bad_request("NIP maksimal 50 karakter"));
        }
        if self.is_active == Some(false) && self.is_default == Some(true) {
            assert_default_requires_active(true, false)?;
        }
        Ok(self)
    }
}
