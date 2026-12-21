use platform_core::error::AppError;

use crate::modules::users::domain::{CreateUserDto, UserPublicResponseDto, validate_identifier};
use crate::modules::users::repo;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    dto: &CreateUserDto,
) -> Result<UserPublicResponseDto, AppError> {
    let identifier = validate_identifier(&dto.identifier)?;
    platform_core::password_policy::check_password(&dto.password, Some(&identifier))?;
    let hash = state.password.hash(&dto.password).await?;
    repo::create_user(&state.pool, &identifier, &hash).await
}
