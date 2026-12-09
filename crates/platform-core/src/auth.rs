use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::error::AppError;
use crate::identity::IdentityPort;

pub trait HasIdentityPort {
    fn identity_port(&self) -> Arc<dyn IdentityPort>;
}

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: String,
    pub identifier: String,
    pub session_id: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl AuthenticatedUser {
    pub fn user_uuid(&self) -> Result<Uuid, AppError> {
        Uuid::parse_str(&self.user_id)
            .map_err(|_| AppError::unauthorized("ID pengguna pada sesi tidak valid"))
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
            .ok_or_else(|| AppError::unauthorized("Token otorisasi diperlukan"))?;
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::unauthorized("Format token otorisasi tidak valid"))?;

        let identity = state
            .identity_port()
            .resolve(token)
            .await?
            .ok_or_else(|| AppError::unauthorized("Sesi tidak aktif atau sudah berakhir"))?;

        Ok(Self {
            user_id: identity.user_id,
            identifier: identity.identifier,
            session_id: identity.session_id,
            roles: identity.roles,
            permissions: identity.permissions,
        })
    }
}
