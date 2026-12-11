use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use rand::Rng;
use uuid::Uuid;

use crate::modules::auth::domain::SessionRecord;
use crate::modules::auth::repo::{commands, queries};
use crate::modules::auth::session_policy::{is_usable, slid_expiry};
use crate::shared::sha256_hex;
use crate::state::IdentityState;

pub struct OpenedCentralSession {
    pub token: String,
    pub max_age_secs: i64,
}

pub async fn open_central_session(
    state: &IdentityState,
    user_id: Uuid,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<OpenedCentralSession, AppError> {
    let mut raw = [0u8; 32];
    rand::rng().fill_bytes(&mut raw);
    let token = URL_SAFE_NO_PAD.encode(raw);
    let now = Timestamp::now();
    let max_age_secs =
        i64::try_from(state.jwt.absolute_session_ttl().as_secs()).unwrap_or(2_592_000);
    let absolute_expires_at = now
        .checked_add(SignedDuration::from_secs(max_age_secs))
        .unwrap_or(Timestamp::MAX);
    let expires_at = slid_expiry(now, state.jwt.refresh_ttl(), absolute_expires_at);
    let token_hash = sha256_hex(&token);

    commands::create_session(
        &state.pool,
        &commands::NewSession {
            id: Uuid::new_v4(),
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

    Ok(OpenedCentralSession {
        token,
        max_age_secs,
    })
}

pub async fn find_central_session(
    state: &IdentityState,
    token: Option<&str>,
) -> Result<Option<SessionRecord>, AppError> {
    let Some(raw) = token.filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let hash = sha256_hex(raw);
    let Some(session) = queries::find_session_by_token_hash(&state.pool, &hash).await? else {
        return Ok(None);
    };
    if session.parent_session_id.is_some()
        || !is_usable(&session, Timestamp::now())
        || !session.user_is_active
        || session.user_deleted_at.is_some()
    {
        return Ok(None);
    }
    Ok(Some(session))
}
