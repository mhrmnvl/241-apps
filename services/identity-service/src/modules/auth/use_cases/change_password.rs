use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::auth::domain::ChangePasswordDto;
use crate::modules::auth::repo::{commands, queries};
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    user_id: Uuid,
    current_session_id: Uuid,
    dto: &ChangePasswordDto,
) -> Result<(), AppError> {
    if dto.new_password.len() < 8 {
        return Err(AppError::bad_request("Kata sandi baru minimal 8 karakter"));
    }
    let user = queries::find_user_by_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("User not found"))?;
    let Some(stored_hash) = user.password_hash.as_deref() else {
        return Err(AppError::bad_request(
            "This account has no password to change — it signs in through Google.",
        ));
    };
    let outcome = state
        .password
        .verify(&dto.current_password, stored_hash)
        .await?;
    if !outcome.valid {
        return Err(AppError::bad_request("Password saat ini salah"));
    }
    if dto.current_password == dto.new_password {
        return Err(AppError::bad_request(
            "New password must differ from the current one",
        ));
    }
    let new_hash = state.password.hash(&dto.new_password).await?;
    commands::update_user_password(&state.pool, user_id, &new_hash).await?;
    commands::revoke_all_other_sessions(&state.pool, user_id, Some(current_session_id)).await?;
    Ok(())
}
