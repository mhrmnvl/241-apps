use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::auth::domain::{AuthLoginResponseDto, AuthLoginUserResponseDto, LoginDto};
use crate::modules::auth::repo::commands;
use crate::modules::auth::session_policy::{is_applicant, slid_expiry};
use crate::shared::identity_port::load_user_grants;
use crate::shared::sha256_hex;
use crate::state::IdentityState;

use super::credentials::verify_credentials_with_upgrade;

pub struct LoginOutput {
    pub response: AuthLoginResponseDto,
    pub refresh_token: String,
    pub refresh_max_age_secs: i64,
}

pub async fn execute(
    state: &IdentityState,
    dto: &LoginDto,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<LoginOutput, AppError> {
    let user = verify_credentials_with_upgrade(state, &dto.identifier, &dto.password).await?;
    if !is_applicant(&user.role_codes) {
        return Err(AppError::forbidden("Staf masuk lewat akun sekolah"));
    }

    let session_id = Uuid::new_v4();
    let (access_token, refresh_token) =
        issue_token_pair(state, user.id, session_id, &user.identifier).await?;
    let refresh_max_age_secs = persist_session(
        state,
        session_id,
        user.id,
        &refresh_token,
        user_agent,
        ip_address,
    )
    .await?;

    Ok(LoginOutput {
        response: AuthLoginResponseDto {
            access_token,
            user: AuthLoginUserResponseDto {
                id: user.id.to_string(),
                identifier: user.identifier,
                is_active: user.is_active,
                role_codes: user.role_codes,
            },
        },
        refresh_token,
        refresh_max_age_secs,
    })
}

async fn issue_token_pair(
    state: &IdentityState,
    user_id: Uuid,
    session_id: Uuid,
    identifier: &str,
) -> Result<(String, String), AppError> {
    let (role_codes, permissions) = load_user_grants(&state.pool, user_id).await?;
    let uid = user_id.to_string();
    let sid = session_id.to_string();
    let access = state
        .jwt
        .sign_access(&uid, &sid, identifier, &role_codes, &permissions)?;
    let refresh = state.jwt.sign_refresh(&uid, &sid, identifier)?;
    Ok((access, refresh))
}

async fn persist_session(
    state: &IdentityState,
    session_id: Uuid,
    user_id: Uuid,
    refresh_token: &str,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<i64, AppError> {
    let token_hash = sha256_hex(refresh_token);
    let now = Timestamp::now();
    let abs_secs = i64::try_from(state.jwt.absolute_session_ttl().as_secs()).unwrap_or(2_592_000);
    let absolute_expires_at = now
        .checked_add(SignedDuration::from_secs(abs_secs))
        .unwrap_or(Timestamp::MAX);
    let expires_at = slid_expiry(now, state.jwt.refresh_ttl(), absolute_expires_at);
    commands::create_session(
        &state.pool,
        &commands::NewSession {
            id: session_id,
            user_id,
            token_hash: &token_hash,
            user_agent,
            ip_address,
            expires_at,
            absolute_expires_at,
            parent_session_id: None,
            app_key: None,
        },
    )
    .await?;
    Ok(expires_at.duration_since(now).as_secs().max(0))
}
