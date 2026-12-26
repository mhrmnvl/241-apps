use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileNameResponseDto;

pub async fn find_names_by_user_ids(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<ProfileNameResponseDto>, AppError> {
    let rows: Vec<(Uuid, String, String, bool, Option<String>)> = sqlx::query_as(
        "SELECT p.user_id, u.username, p.name, u.is_active, f.storage_key AS avatar_storage_key
         FROM profiles p
         JOIN users u ON u.id = p.user_id
         LEFT JOIN files f ON f.id = p.avatar_file_id AND f.deleted_at IS NULL
         WHERE p.user_id = ANY($1)
         ORDER BY p.user_id ASC",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(user_id, username, name, is_active, avatar_storage_key)| ProfileNameResponseDto {
                user_id,
                username,
                name,
                is_active,
                avatar_storage_key,
            },
        )
        .collect())
}
