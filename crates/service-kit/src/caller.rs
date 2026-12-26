use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::access_control::assert_permissions;
use crate::auth::{AuthenticatedUser, HasIdentityPort};
use crate::error::AppError;
use crate::provisioning::{HasProvisioningToken, PROVISIONING_HEADER, ProvisioningToken};

pub enum Caller {
    Service,
    User(AuthenticatedUser),
}

impl Caller {
    pub fn assert_permissions(&self, required: &[&str]) -> Result<(), AppError> {
        match self {
            Self::Service => Ok(()),
            Self::User(user) => assert_permissions(user, required),
        }
    }
}

impl<S> FromRequestParts<S> for Caller
where
    S: HasIdentityPort + HasProvisioningToken + Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        if parts.headers.contains_key(PROVISIONING_HEADER) {
            ProvisioningToken::from_request_parts(parts, state).await?;
            return Ok(Self::Service);
        }
        AuthenticatedUser::from_request_parts(parts, state)
            .await
            .map(Self::User)
    }
}
