use platform_core::error::AppError;

use crate::modules::auth::domain::AuthIntrospectionResponseDto;
use crate::shared::identity_port::introspect_access_token;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    token: &str,
) -> Result<AuthIntrospectionResponseDto, AppError> {
    let Some(identity) = introspect_access_token(&state.pool, &state.jwt, token).await? else {
        return Ok(AuthIntrospectionResponseDto {
            active: false,
            user_id: None,
            username: None,
            session_id: None,
            role_codes: None,
            permissions: None,
        });
    };
    let platform_core::identity::Identity {
        user_id,
        identifier: username,
        session_id,
        roles: role_codes,
        permissions,
    } = identity;
    Ok(AuthIntrospectionResponseDto {
        active: true,
        user_id: Some(user_id),
        username: Some(username),
        session_id: Some(session_id),
        role_codes: Some(role_codes),
        permissions: Some(permissions),
    })
}
