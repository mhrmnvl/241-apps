use service_kit::error::AppError;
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
    let user = queries::find_user_by_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("USER_NOT_FOUND"))?;
    service_kit::password_policy::check_password(&dto.new_password, Some(&user.username))?;
    let Some(stored_hash) = user.password_hash.as_deref() else {
        return Err(AppError::bad_request("GOOGLE_ACCOUNT_HAS_NO_PASSWORD"));
    };
    let outcome = state
        .password
        .verify(&dto.current_password, stored_hash)
        .await?;
    if !outcome.valid {
        return Err(AppError::bad_request("CURRENT_PASSWORD_WRONG"));
    }
    if dto.current_password == dto.new_password {
        return Err(AppError::bad_request("PASSWORD_UNCHANGED"));
    }
    let new_hash = state.password.hash(&dto.new_password).await?;
    let mut tx = state.pool.begin().await?;
    commands::update_user_password(&mut *tx, user_id, &new_hash).await?;
    commands::revoke_all_other_sessions(&mut *tx, user_id, current_session_id).await?;
    tx.commit().await?;
    Ok(())
}
