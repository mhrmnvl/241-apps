use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::auth::domain::{
    AuthRefreshResponseDto, AuthSessionUserResponseDto, SessionRecord,
};
use crate::modules::auth::repo::{commands, queries};
use crate::modules::auth::session_policy::{
    is_usable, slid_expiry, within_recovery_grace, within_reuse_grace,
};
use crate::shared::identity_port::load_user_grants;
use crate::shared::{constant_time_eq, sha256_hex};
use crate::state::IdentityState;

pub struct RefreshOutput {
    pub response: AuthRefreshResponseDto,
    pub refresh_token: Option<String>,
    pub refresh_max_age_secs: Option<i64>,
}

pub async fn execute_refresh(
    state: &IdentityState,
    refresh_token: &str,
    recover_lost_rotation: bool,
) -> Result<RefreshOutput, AppError> {
    let now = Timestamp::now();
    let claims = state.jwt.verify_refresh(refresh_token, now.as_second())?;
    let session_id = Uuid::parse_str(&claims.session_id)
        .map_err(|_| AppError::unauthorized("Sesi Anda telah berakhir. Silakan login kembali."))?;

    let session = queries::find_session_with_user(&state.pool, session_id)
        .await?
        .filter(|s| is_usable(s, now))
        .ok_or_else(|| {
            AppError::unauthorized("Sesi Anda telah berakhir. Silakan login kembali.")
        })?;
    if !session.user_is_active || session.user_deleted_at.is_some() {
        return Err(AppError::unauthorized(
            "Akun Anda dinonaktifkan. Hubungi administrator.",
        ));
    }

    let incoming_hash = sha256_hex(refresh_token);
    if !constant_time_eq(&incoming_hash, &session.token_hash) {
        return handle_mismatch(state, &session, &incoming_hash, now, recover_lost_rotation).await;
    }
    rotate_session(state, &session, now).await
}

async fn handle_mismatch(
    state: &IdentityState,
    session: &SessionRecord,
    incoming_hash: &str,
    now: Timestamp,
    recover_lost_rotation: bool,
) -> Result<RefreshOutput, AppError> {
    let matches_prev = session
        .previous_token_hash
        .as_deref()
        .is_some_and(|prev| constant_time_eq(incoming_hash, prev));
    let just_replaced = matches_prev && within_reuse_grace(session.previous_rotated_at, now);
    let lost_rotation = !just_replaced
        && recover_lost_rotation
        && matches_prev
        && within_recovery_grace(session.previous_rotated_at, now);

    if !just_replaced && !lost_rotation {
        commands::revoke_session(&state.pool, session.id).await?;
        tracing::warn!(session_id = %session.id, "token reuse detected; session revoked");
        return Err(AppError::unauthorized(
            "Sesi Anda dihentikan demi keamanan. Silakan login kembali.",
        ));
    }
    if just_replaced {
        return issue_access_only(state, session).await;
    }
    rotate_session(state, session, now).await
}

async fn issue_access_only(
    state: &IdentityState,
    session: &SessionRecord,
) -> Result<RefreshOutput, AppError> {
    let (role_codes, permissions) = load_user_grants(&state.pool, session.user_id).await?;
    let uid = session.user_id.to_string();
    let sid = session.id.to_string();
    let access_token =
        state
            .jwt
            .sign_access(&uid, &sid, &session.username, &role_codes, &permissions)?;
    Ok(RefreshOutput {
        response: AuthRefreshResponseDto {
            access_token,
            user: AuthSessionUserResponseDto {
                id: uid,
                username: session.username.clone(),
                is_active: session.user_is_active,
            },
        },
        refresh_token: None,
        refresh_max_age_secs: None,
    })
}

async fn rotate_session(
    state: &IdentityState,
    session: &SessionRecord,
    now: Timestamp,
) -> Result<RefreshOutput, AppError> {
    let (role_codes, permissions) = load_user_grants(&state.pool, session.user_id).await?;
    let uid = session.user_id.to_string();
    let sid = session.id.to_string();
    let access_token =
        state
            .jwt
            .sign_access(&uid, &sid, &session.username, &role_codes, &permissions)?;
    let new_refresh = state.jwt.sign_refresh(&uid, &sid, &session.username)?;
    let new_hash = sha256_hex(&new_refresh);
    let expires_at = slid_expiry(now, state.jwt.refresh_ttl(), session.absolute_expires_at);
    let rotated = commands::update_session_token(
        &state.pool,
        session.id,
        &session.token_hash,
        &new_hash,
        now,
        expires_at,
    )
    .await?;

    let user = AuthSessionUserResponseDto {
        id: uid,
        username: session.username.clone(),
        is_active: session.user_is_active,
    };
    if !rotated {
        return Ok(RefreshOutput {
            response: AuthRefreshResponseDto { access_token, user },
            refresh_token: None,
            refresh_max_age_secs: None,
        });
    }
    slide_parent_if_any(state, session, now).await;
    let max_age = expires_at.duration_since(now).as_secs().max(0);
    Ok(RefreshOutput {
        response: AuthRefreshResponseDto { access_token, user },
        refresh_token: Some(new_refresh),
        refresh_max_age_secs: Some(max_age),
    })
}

async fn slide_parent_if_any(state: &IdentityState, session: &SessionRecord, now: Timestamp) {
    if let (Some(parent_id), Some(parent_abs)) = (
        session.parent_session_id,
        session.parent_absolute_expires_at,
    ) {
        let parent_exp = slid_expiry(now, state.jwt.refresh_ttl(), parent_abs);
        let _ = commands::slide_session(&state.pool, parent_id, parent_exp, now).await;
    }
}
