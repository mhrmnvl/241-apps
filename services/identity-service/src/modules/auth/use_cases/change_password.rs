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
    let user = queries::find_user_by_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan"))?;
    platform_core::password_policy::check_password(&dto.new_password, Some(&user.username))?;
    let Some(stored_hash) = user.password_hash.as_deref() else {
        return Err(AppError::bad_request(
            "Akun ini login lewat Google sehingga tidak memiliki kata sandi untuk diubah.",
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
            "Password baru harus berbeda dari password saat ini",
        ));
    }
    let new_hash = state.password.hash(&dto.new_password).await?;
    commands::update_user_password(&state.pool, user_id, &new_hash).await?;
    commands::revoke_all_other_sessions(&state.pool, user_id, Some(current_session_id)).await?;
    Ok(())
}
