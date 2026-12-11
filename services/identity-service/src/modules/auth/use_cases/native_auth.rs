use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::catalog;
use crate::modules::auth::native_domain::{
    NativeAuthResponseDto, NativeLoginDto, NativeLogoutDto, NativeRefreshDto, NativeUserDto,
    native_user_agent, validate_device_id,
};
use crate::modules::auth::repo::{commands, queries};
use crate::modules::auth::session_policy::slid_expiry;
use crate::modules::auth::use_cases::credentials::verify_credentials_with_upgrade;
use crate::modules::auth::use_cases::logout::revoke_session_family_by_id;
use crate::modules::auth::use_cases::refresh::execute_refresh;
use crate::shared::identity_port::load_user_grants;
use crate::shared::sha256_hex;
use crate::state::IdentityState;

pub async fn login(
    state: &IdentityState,
    dto: &NativeLoginDto,
    ip_address: Option<&str>,
) -> Result<NativeAuthResponseDto, AppError> {
    let device_id = validate_device_id(&dto.device_id)?;
    let user = verify_credentials_with_upgrade(state, &dto.identifier, &dto.password).await?;
    let allowed = catalog::native_exam_role_codes();
    let is_allowed = user
        .role_codes
        .iter()
        .any(|code| allowed.iter().any(|ok| ok == code));
    if !is_allowed {
        return Err(AppError::forbidden(
            "Akun ini tidak dapat masuk lewat aplikasi ujian",
        ));
    }

    let session_id = Uuid::new_v4();
    let (role_codes, permissions) = load_user_grants(&state.pool, user.id).await?;
    let uid = user.id.to_string();
    let sid = session_id.to_string();
    let access_token =
        state
            .jwt
            .sign_access(&uid, &sid, &user.identifier, &role_codes, &permissions)?;
    let refresh_token = state.jwt.sign_refresh(&uid, &sid, &user.identifier)?;
    persist_native_session(
        state,
        session_id,
        user.id,
        &refresh_token,
        &device_id,
        ip_address,
    )
    .await?;

    Ok(NativeAuthResponseDto {
        access_token,
        refresh_token: Some(refresh_token),
        expires_in: state.jwt.access_ttl_secs(),
        user: NativeUserDto {
            id: uid,
            name: user.profile_name.unwrap_or(user.identifier),
            role_codes,
        },
    })
}

pub async fn refresh(
    state: &IdentityState,
    dto: &NativeRefreshDto,
) -> Result<NativeAuthResponseDto, AppError> {
    let device_id = validate_device_id(&dto.device_id)?;
    let now = Timestamp::now();
    let claims = state
        .jwt
        .verify_refresh(&dto.refresh_token, now.as_second())
        .map_err(|_| AppError::unauthorized("Sesi tidak valid"))?;
    let session_id = Uuid::parse_str(&claims.session_id)
        .map_err(|_| AppError::unauthorized("Sesi tidak valid"))?;
    let session = queries::find_session_with_user(&state.pool, session_id)
        .await?
        .ok_or_else(|| AppError::unauthorized("Sesi tidak valid"))?;

    let expected_ua = native_user_agent(&device_id);
    if session.user_agent.as_deref() != Some(expected_ua.as_str()) {
        return Err(AppError::unauthorized("Sesi tidak valid"));
    }

    let out = execute_refresh(state, &dto.refresh_token, true).await?;
    let (role_codes, _) = load_user_grants(&state.pool, session.user_id).await?;
    let profile_name: Option<String> =
        sqlx::query_scalar("SELECT name FROM profiles WHERE user_id = $1")
            .bind(session.user_id)
            .fetch_optional(&state.pool)
            .await?;

    Ok(NativeAuthResponseDto {
        access_token: out.response.access_token,
        refresh_token: out.refresh_token,
        expires_in: state.jwt.access_ttl_secs(),
        user: NativeUserDto {
            id: session.user_id.to_string(),
            name: profile_name.unwrap_or(out.response.user.identifier),
            role_codes,
        },
    })
}

pub async fn logout(state: &IdentityState, dto: &NativeLogoutDto) -> Result<(), AppError> {
    let Ok(claims) = state
        .jwt
        .verify_refresh(&dto.refresh_token, Timestamp::now().as_second())
    else {
        return Ok(());
    };
    let Ok(session_id) = Uuid::parse_str(&claims.session_id) else {
        return Ok(());
    };
    revoke_session_family_by_id(&state.pool, session_id).await
}

async fn persist_native_session(
    state: &IdentityState,
    session_id: Uuid,
    user_id: Uuid,
    refresh_token: &str,
    device_id: &str,
    ip_address: Option<&str>,
) -> Result<(), AppError> {
    let token_hash = sha256_hex(refresh_token);
    let now = Timestamp::now();
    let abs_secs = i64::try_from(state.jwt.absolute_session_ttl().as_secs()).unwrap_or(2_592_000);
    let absolute_expires_at = now
        .checked_add(SignedDuration::from_secs(abs_secs))
        .unwrap_or(Timestamp::MAX);
    let expires_at = slid_expiry(now, state.jwt.refresh_ttl(), absolute_expires_at);
    let ua = native_user_agent(device_id);
    commands::create_session(
        &state.pool,
        &commands::NewSession {
            id: session_id,
            user_id,
            token_hash: &token_hash,
            user_agent: Some(&ua),
            ip_address,
            expires_at,
            absolute_expires_at,
            parent_session_id: None,
            app_key: None,
        },
    )
    .await
}
