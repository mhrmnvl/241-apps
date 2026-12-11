use jiff::Timestamp;
use platform_core::error::AppError;

use crate::modules::auth::domain::ResetPasswordDto;
use crate::modules::auth::repo::{commands, queries};
use crate::shared::sha256_hex;
use crate::state::IdentityState;

pub async fn execute(state: &IdentityState, dto: &ResetPasswordDto) -> Result<(), AppError> {
    if dto.new_password.len() < 8 {
        return Err(AppError::bad_request("Kata sandi baru minimal 8 karakter"));
    }
    let token_hash = sha256_hex(&dto.token);
    let (token_id, user_id) =
        queries::find_active_password_reset_token(&state.pool, &token_hash, Timestamp::now())
            .await?
            .ok_or_else(|| {
                AppError::bad_request("Password reset link is invalid or has expired")
            })?;

    let new_hash = state.password.hash(&dto.new_password).await?;
    if !commands::consume_reset_token_and_update_password(&state.pool, token_id, user_id, &new_hash)
        .await?
    {
        return Err(AppError::bad_request(
            "Password reset link is invalid or has expired",
        ));
    }
    Ok(())
}
