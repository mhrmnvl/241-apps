use chrono::Utc;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::auth::repo::{commands, queries};
use crate::modules::auth::session_policy::{is_usable, slid_expiry};
use crate::modules::auth::use_cases::logout::revoke_session_family_by_id;
use crate::modules::sso::domain::{AuthCodeRecord, SsoExchangeDto, SsoExchangeResponseDto};
use crate::modules::sso::policy::pkce_s256_challenge;
use crate::modules::sso::repo;
use crate::shared::identity_port::load_user_grants;
use crate::shared::{constant_time_eq, sha256_hex};
use crate::state::IdentityState;

pub struct SsoExchangeOutput {
    pub response: SsoExchangeResponseDto,
    pub refresh_token: String,
    pub refresh_max_age_secs: i64,
}

fn invalid_code() -> AppError {
    AppError::bad_request("Kode masuk tidak valid")
}

pub async fn execute(
    state: &IdentityState,
    dto: &SsoExchangeDto,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<SsoExchangeOutput, AppError> {
    let now = Utc::now();
    let code_hash = sha256_hex(&dto.code);
    let record = repo::find_authorization_code(&state.pool, &code_hash)
        .await?
        .ok_or_else(invalid_code)?;

    if record.used_at.is_some() {
        if let Some(child_id) = record.child_session_id {
            let _ = revoke_session_family_by_id(&state.pool, child_id).await;
        }
        return Err(invalid_code());
    }
    verify_code_record(&record, dto, now)?;

    let parent = queries::find_session_with_user(&state.pool, record.parent_session_id)
        .await?
        .filter(|s| is_usable(s, now) && s.user_is_active && s.user_deleted_at.is_none())
        .ok_or_else(invalid_code)?;

    let child_id = Uuid::new_v4();
    if !repo::claim_authorization_code(&state.pool, record.id, child_id, now).await? {
        return Err(invalid_code());
    }

    create_child_session(
        state,
        &parent,
        &record.app_key,
        child_id,
        now,
        user_agent,
        ip_address,
    )
    .await
}

fn verify_code_record(
    record: &AuthCodeRecord,
    dto: &SsoExchangeDto,
    now: chrono::DateTime<Utc>,
) -> Result<(), AppError> {
    let computed = pkce_s256_challenge(&dto.code_verifier);
    if record.expires_at <= now
        || record.redirect_uri != dto.redirect_uri
        || !constant_time_eq(&computed, &record.code_challenge)
    {
        return Err(invalid_code());
    }
    Ok(())
}

async fn create_child_session(
    state: &IdentityState,
    parent: &crate::modules::auth::domain::SessionRecord,
    app_key: &str,
    child_id: Uuid,
    now: chrono::DateTime<Utc>,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<SsoExchangeOutput, AppError> {
    let (role_codes, permissions) = load_user_grants(&state.pool, parent.user_id).await?;
    let uid = parent.user_id.to_string();
    let cid = child_id.to_string();
    let access_token = state.jwt.sign_access(
        &uid,
        &cid,
        &parent.user_identifier,
        &role_codes,
        &permissions,
    )?;
    let refresh_token = state
        .jwt
        .sign_refresh(&uid, &cid, &parent.user_identifier)?;
    let token_hash = sha256_hex(&refresh_token);
    let expires_at = slid_expiry(now, state.jwt.refresh_ttl(), parent.absolute_expires_at);
    let max_age = expires_at.signed_duration_since(now).num_seconds().max(0);

    commands::create_session(
        &state.pool,
        &commands::NewSession {
            id: child_id,
            user_id: parent.user_id,
            token_hash: &token_hash,
            user_agent,
            ip_address,
            expires_at,
            absolute_expires_at: parent.absolute_expires_at,
            parent_session_id: Some(parent.id),
            app_key: Some(app_key),
        },
    )
    .await?;

    Ok(SsoExchangeOutput {
        response: SsoExchangeResponseDto { access_token },
        refresh_token,
        refresh_max_age_secs: max_age,
    })
}
