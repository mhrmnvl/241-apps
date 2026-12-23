use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog;
use crate::modules::roles::repo::{commands, queries};

pub async fn execute(
    pool: &PgPool,
    role_id: Uuid,
    target_user_id: Uuid,
    caller_id: Uuid,
) -> Result<(), AppError> {
    let role = queries::find_role_row(pool, role_id)
        .await?
        .ok_or_else(|| AppError::not_found("Role tidak ditemukan"))?;
    if role.code == catalog::break_glass_role_code()
        && !queries::is_user_break_glass(pool, caller_id).await?
    {
        return Err(AppError::not_found("Role tidak ditemukan"));
    }
    if !queries::user_exists(pool, target_user_id).await? {
        return Err(AppError::not_found("Pengguna tidak ditemukan"));
    }
    commands::assign_role(pool, role_id, target_user_id).await
}
