use service_kit::error::AppError;
use uuid::Uuid;

use crate::modules::auth::domain::AuthMeResponseDto;
use crate::modules::auth::repo::queries;
use crate::shared::identity_port::load_user_grants;
use crate::state::IdentityState;

pub async fn execute(state: &IdentityState, user_id: Uuid) -> Result<AuthMeResponseDto, AppError> {
    let user = queries::find_user_by_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("USER_NOT_FOUND"))?;
    let (role_codes, permissions) = load_user_grants(&state.pool, user.id).await?;
    let role_names = queries::list_role_names(&state.pool, user.id).await?;
    Ok(AuthMeResponseDto {
        id: user.id.to_string(),
        username: user.username,
        is_active: user.is_active,
        name: user.profile_name,
        role_codes,
        role_names,
        permissions,
    })
}
