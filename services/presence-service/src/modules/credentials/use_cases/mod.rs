pub(super) mod issue;
pub(super) mod read;
pub(super) mod replace;
pub(super) mod revoke;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use platform_core::error::AppError;
use rand::Rng;
use uuid::Uuid;

use crate::modules::credentials::domain::CredentialHolderDto;
use platform_core::profiles::{NameProfile, ProfileLookup};

pub(super) fn generate_credential_code() -> String {
    let mut raw = [0u8; 16];
    rand::rng().fill_bytes(&mut raw);
    URL_SAFE_NO_PAD.encode(raw)
}

pub(super) async fn resolve_single_holder(
    profile_lookup: &dyn ProfileLookup<NameProfile>,
    user_id: Uuid,
) -> Result<CredentialHolderDto, AppError> {
    let profiles = profile_lookup.find_by_user_ids(&[user_id]).await?;
    Ok(CredentialHolderDto::from_profile(
        user_id,
        profiles.get(&user_id),
    ))
}
