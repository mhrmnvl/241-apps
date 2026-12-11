use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use rand::Rng;

use crate::catalog;
use crate::modules::auth::use_cases::central_session::find_central_session;
use crate::modules::sso::domain::SsoAuthorizeQuery;
use crate::modules::sso::policy::{can_open_app, encode_uri_component};
use crate::modules::sso::repo;
use crate::shared::identity_port::load_user_grants;
use crate::shared::sha256_hex;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    query: &SsoAuthorizeQuery,
    central_token: Option<&str>,
    request_path: &str,
) -> Result<String, AppError> {
    let registered = state.config.sso_apps.get(&query.app);
    if !catalog::is_sso_app_key(&query.app)
        || registered.map(String::as_str) != Some(query.redirect_uri.as_str())
        || query.code_challenge.trim().is_empty()
        || query.state.trim().is_empty()
    {
        return Err(AppError::bad_request(
            "Aplikasi atau alamat kembali tidak terdaftar",
        ));
    }

    let accounts = &state.config.sso_accounts_origin;
    let Some(session) = find_central_session(state, central_token).await? else {
        return Ok(format!(
            "{accounts}/login?continue={}",
            encode_uri_component(request_path)
        ));
    };

    let (role_codes, permissions) = load_user_grants(&state.pool, session.user_id).await?;
    if !can_open_app(&query.app, &role_codes, &permissions) {
        return Ok(format!("{accounts}/?denied={}", query.app));
    }

    let mut raw = [0u8; 32];
    rand::rng().fill_bytes(&mut raw);
    let code = URL_SAFE_NO_PAD.encode(raw);
    let code_hash = sha256_hex(&code);
    let expires_at = Timestamp::now()
        .checked_add(SignedDuration::from_secs(60))
        .unwrap_or(Timestamp::MAX);

    repo::create_authorization_code(
        &state.pool,
        &code_hash,
        session.id,
        &query.app,
        &query.redirect_uri,
        &query.code_challenge,
        expires_at,
    )
    .await?;

    let mut location = reqwest::Url::parse(&query.redirect_uri)
        .map_err(|_| AppError::bad_request("Aplikasi atau alamat kembali tidak terdaftar"))?;
    {
        let mut pairs = location.query_pairs_mut();
        pairs.append_pair("code", &code);
        pairs.append_pair("state", &query.state);
    }
    Ok(location.into())
}
