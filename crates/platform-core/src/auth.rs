use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::change_log::ChangeActor;
use crate::error::AppError;
use crate::identity::IdentityPort;

pub trait HasIdentityPort {
    fn identity_port(&self) -> Arc<dyn IdentityPort>;
}

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: String,
    pub username: String,
    pub session_id: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl AuthenticatedUser {
    pub fn user_uuid(&self) -> Result<Uuid, AppError> {
        Uuid::parse_str(&self.user_id).map_err(|_| AppError::unauthorized("INVALID_SESSION_USER"))
    }
}

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: HasIdentityPort + Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::unauthorized("ACCESS_TOKEN_REQUIRED"))?;
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::unauthorized("INVALID_ACCESS_TOKEN"))?;

        let identity = state
            .identity_port()
            .resolve(token)
            .await?
            .ok_or_else(|| AppError::unauthorized("SESSION_ENDED"))?;

        if let Some(actor) = parts.extensions.get::<ChangeActor>() {
            actor.set(&identity.user_id);
        }
        Ok(Self {
            user_id: identity.user_id,
            username: identity.username,
            session_id: identity.session_id,
            roles: identity.roles,
            permissions: identity.permissions,
        })
    }
}
