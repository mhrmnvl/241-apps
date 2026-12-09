use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::error::AppError;

pub const PROVISIONING_HEADER: &str = "x-provisioning-token";

pub trait HasProvisioningToken {
    fn provisioning_token(&self) -> &str;
}

pub struct ProvisioningToken;

pub fn verify_provisioning_token(headers: &HeaderMap, expected: &str) -> Result<(), AppError> {
    if expected.is_empty() {
        return Err(AppError::unauthorized("Provisioning token tidak valid"));
    }
    let Some(provided) = headers
        .get(PROVISIONING_HEADER)
        .and_then(|value| value.to_str().ok())
    else {
        return Err(AppError::unauthorized("Provisioning token diperlukan"));
    };
    let provided_digest = Sha256::digest(provided.as_bytes());
    let expected_digest = Sha256::digest(expected.as_bytes());
    let eq = provided_digest.ct_eq(&expected_digest);
    if bool::from(eq) {
        Ok(())
    } else {
        Err(AppError::unauthorized("Provisioning token tidak valid"))
    }
}

impl<S> FromRequestParts<S> for ProvisioningToken
where
    S: HasProvisioningToken + Send + Sync,
{
    type Rejection = AppError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let res =
            verify_provisioning_token(&parts.headers, state.provisioning_token()).map(|()| Self);
        std::future::ready(res)
    }
}
