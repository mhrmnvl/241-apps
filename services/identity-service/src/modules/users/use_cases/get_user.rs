use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::users::domain::UserWithRolesDto;
use crate::modules::users::repo;

pub async fn execute(pool: &PgPool, id: Uuid) -> Result<UserWithRolesDto, AppError> {
    repo::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("USER_NOT_FOUND"))
}
