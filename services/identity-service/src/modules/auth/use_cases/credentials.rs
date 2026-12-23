use crate::modules::auth::lockout;
use jiff::Timestamp;
use platform_core::error::AppError;

use crate::modules::auth::domain::VerifiedUser;
use crate::modules::auth::repo::{commands, queries};
use crate::state::IdentityState;

pub async fn verify_credentials_with_upgrade(
    state: &IdentityState,
    login: &str,
    password: &str,
) -> Result<VerifiedUser, AppError> {
    let user = queries::find_user_by_login(&state.pool, login)
        .await?
        .ok_or_else(|| AppError::unauthorized("Username atau kata sandi salah."))?;
    if !user.is_active || user.deleted_at.is_some() {
        return Err(AppError::unauthorized("Username atau kata sandi salah."));
    }
    let Some(stored_hash) = user.password_hash.as_deref() else {
        return Err(AppError::unauthorized("Username atau kata sandi salah."));
    };
    lockout::ensure_not_locked(&state.pool, user.id, Timestamp::now()).await?;
    let outcome = state.password.verify(password, stored_hash).await?;
    if !outcome.valid {
        lockout::record_failure(&state.pool, user.id, Timestamp::now()).await?;
        return Err(AppError::unauthorized("Username atau kata sandi salah."));
    }
    lockout::reset(&state.pool, user.id).await?;
    if outcome.needs_rehash {
        rehash_in_place(state, user.id, password).await;
    }
    let _ = commands::touch_last_login(&state.pool, user.id).await;
    Ok(user)
}

async fn rehash_in_place(state: &IdentityState, user_id: uuid::Uuid, password: &str) {
    let result = match state.password.hash(password).await {
        Ok(upgraded) => commands::update_user_password(&state.pool, user_id, &upgraded).await,
        Err(err) => Err(err),
    };
    if let Err(err) = result {
        tracing::warn!(user_id = %user_id, error = %err, "transparent rehash failed");
    }
}
