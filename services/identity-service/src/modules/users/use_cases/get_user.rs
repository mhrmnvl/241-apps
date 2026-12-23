use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::users::domain::UserPublicResponseDto;
use crate::modules::users::repo;

pub async fn execute(pool: &PgPool, id: Uuid) -> Result<UserPublicResponseDto, AppError> {
    repo::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan"))
}
