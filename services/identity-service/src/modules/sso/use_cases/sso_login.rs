use platform_core::error::AppError;

use crate::modules::auth::domain::LoginDto;
use crate::modules::auth::session_policy::is_staff;
use crate::modules::auth::use_cases::central_session::{
    OpenedCentralSession, open_central_session,
};
use crate::modules::auth::use_cases::credentials::verify_credentials_with_upgrade;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    dto: &LoginDto,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<OpenedCentralSession, AppError> {
    let user = verify_credentials_with_upgrade(state, &dto.identifier, &dto.password).await?;
    if !is_staff(&user.role_codes) {
        return Err(AppError::forbidden("Pendaftar masuk lewat PPDB"));
    }
    open_central_session(state, user.id, user_agent, ip_address).await
}
