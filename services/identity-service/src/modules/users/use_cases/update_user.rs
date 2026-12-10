use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::users::domain::{
    UpdateUserDto, UserPublicResponseDto, validate_identifier, validate_password,
};
use crate::modules::users::repo;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    caller_id: Uuid,
    id: Uuid,
    dto: &UpdateUserDto,
) -> Result<UserPublicResponseDto, AppError> {
    if repo::is_user_break_glass(&state.pool, id).await?
        && !repo::is_user_break_glass(&state.pool, caller_id).await?
    {
        return Err(AppError::forbidden(
            "Break-glass account cannot be modified",
        ));
    }
    let identifier = match dto.identifier.as_deref() {
        Some(raw) => Some(validate_identifier(raw)?),
        None => None,
    };
    let password_hash = match dto.password.as_deref() {
        Some(raw) => {
            validate_password(raw)?;
            Some(state.password.hash(raw).await?)
        }
        None => None,
    };
    repo::update_user(
        &state.pool,
        id,
        identifier.as_deref(),
        password_hash.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::not_found("User not found"))
}
