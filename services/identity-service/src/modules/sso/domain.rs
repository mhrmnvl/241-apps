use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthCodeRecord {
    pub id: Uuid,
    pub parent_session_id: Uuid,
    pub app_key: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
    pub child_session_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct SsoAuthorizeQuery {
    pub app: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub state: String,
}

#[derive(Debug, Deserialize)]
pub struct SsoAccountsQuery {
    pub path: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SsoExchangeDto {
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SsoExchangeResponseDto {
    pub access_token: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SsoAppResponseDto {
    pub key: String,
    pub label: String,
    pub url: String,
}
