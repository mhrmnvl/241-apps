use platform_core::error::AppError;

use crate::modules::users::domain::{CreateUserDto, UserPublicResponseDto, validate_username};
use crate::modules::users::repo;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    dto: &CreateUserDto,
) -> Result<UserPublicResponseDto, AppError> {
    let username = validate_username(&dto.username)?;
    platform_core::password_policy::check_password(&dto.password, Some(&username))?;
    let hash = state.password.hash(&dto.password).await?;
    repo::create_user(&state.pool, &username, &hash).await
}
