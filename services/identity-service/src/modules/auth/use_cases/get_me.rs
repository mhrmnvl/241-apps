use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::auth::domain::AuthMeResponseDto;
use crate::modules::auth::repo::queries;
use crate::shared::identity_port::load_user_grants;
use crate::state::IdentityState;

pub async fn execute(state: &IdentityState, user_id: Uuid) -> Result<AuthMeResponseDto, AppError> {
    let user = queries::find_user_by_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan"))?;
    let (role_codes, permissions) = load_user_grants(&state.pool, user.id).await?;
    Ok(AuthMeResponseDto {
        id: user.id.to_string(),
        username: user.username,
        is_active: user.is_active,
        name: user.profile_name,
        role_codes,
        permissions,
    })
}
