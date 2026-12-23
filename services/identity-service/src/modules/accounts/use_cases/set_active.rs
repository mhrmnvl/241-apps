use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::UserPublicResponseDto;
use crate::modules::accounts::repo::commands;

pub async fn execute(
    pool: &PgPool,
    user_id: Uuid,
    is_active: bool,
) -> Result<UserPublicResponseDto, AppError> {
    commands::set_account_active(pool, user_id, is_active)
        .await?
        .ok_or_else(|| AppError::not_found("Akun tidak ditemukan"))
}
