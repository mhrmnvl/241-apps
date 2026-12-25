use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use serde::Serialize;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::error::AppError;

pub const PROVISIONING_HEADER: &str = "x-provisioning-token";
pub const MAX_ACCOUNT_LOOKUPS: usize = 200;

#[derive(Serialize)]
pub struct NewAccount<'a, T> {
    pub id: Uuid,
    #[serde(flatten)]
    pub input: &'a T,
}

pub async fn make_account_once<T, F, R>(send: F) -> Result<T, AppError>
where
    F: Fn(Uuid) -> R,
    R: Future<Output = Result<T, AppError>>,
{
    let id = Uuid::new_v4();
    match send(id).await {
        Err(AppError::ServiceUnavailable(_)) => send(id).await,
        answered => answered,
    }
}

pub trait HasProvisioningToken {
    fn provisioning_token(&self) -> &str;
}

pub struct ProvisioningToken;

pub fn verify_provisioning_token(headers: &HeaderMap, expected: &str) -> Result<(), AppError> {
    if expected.is_empty() {
        return Err(AppError::unauthorized("INVALID_PROVISIONING_TOKEN"));
    }
    let Some(provided) = headers
        .get(PROVISIONING_HEADER)
        .and_then(|value| value.to_str().ok())
    else {
        return Err(AppError::unauthorized("PROVISIONING_TOKEN_REQUIRED"));
    };
    let provided_digest = Sha256::digest(provided.as_bytes());
    let expected_digest = Sha256::digest(expected.as_bytes());
    let eq = provided_digest.ct_eq(&expected_digest);
    if bool::from(eq) {
        Ok(())
    } else {
        Err(AppError::unauthorized("INVALID_PROVISIONING_TOKEN"))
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
