use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::users::domain::{ListUsersQuery, UserPublicResponseDto};
use crate::modules::users::repo;

pub async fn execute(
    pool: &PgPool,
    query: &ListUsersQuery,
) -> Result<(Vec<UserPublicResponseDto>, i64), AppError> {
    let paging = query.pagination().validated()?;
    repo::list_users(
        pool,
        query.role_code.as_deref(),
        query.search.as_deref(),
        paging.limit,
        paging.offset,
    )
    .await
}
