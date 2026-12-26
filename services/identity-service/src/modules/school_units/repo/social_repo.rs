use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::school_units::sub_domain::{SchoolUnitSocialMediaDto, SocialMediaChoiceDto};

pub async fn list_unit_social_medias(
    pool: &PgPool,
    unit_id: Uuid,
) -> Result<Vec<SchoolUnitSocialMediaDto>, AppError> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT sm.name, sm.base_url, susm.username
         FROM school_unit_social_medias susm
         JOIN social_medias sm ON sm.id = susm.social_media_id
         WHERE susm.school_unit_id = $1 AND sm.deleted_at IS NULL
         ORDER BY sm.name",
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, base_url, username)| SchoolUnitSocialMediaDto {
            name,
            base_url,
            username,
        })
        .collect())
}

pub async fn list_choices(
    pool: &PgPool,
    unit_id: Uuid,
) -> Result<Vec<SocialMediaChoiceDto>, AppError> {
    let rows: Vec<(Uuid, String, String, Option<String>)> = sqlx::query_as(
        "SELECT sm.id AS social_media_id, sm.name, sm.base_url, susm.username
         FROM social_medias sm
         LEFT JOIN school_unit_social_medias susm
           ON susm.social_media_id = sm.id AND susm.school_unit_id = $1
         WHERE sm.deleted_at IS NULL
         ORDER BY sm.name",
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(social_media_id, name, base_url, username)| SocialMediaChoiceDto {
                social_media_id,
                name,
                base_url,
                username,
            },
        )
        .collect())
}

pub async fn count_platforms(pool: &PgPool, ids: &[Uuid]) -> Result<i64, AppError> {
    let count = sqlx::query_scalar(
        "SELECT count(*) FROM social_medias WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub async fn replace_unit_social_medias(
    pool: &PgPool,
    unit_id: Uuid,
    ids: &[Uuid],
    usernames: &[String],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT id FROM school_units WHERE id = $1 FOR UPDATE")
        .bind(unit_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM school_unit_social_medias WHERE school_unit_id = $1")
        .bind(unit_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO school_unit_social_medias (school_unit_id, social_media_id, username)
         SELECT $1, * FROM UNNEST($2::uuid[], $3::text[])",
    )
    .bind(unit_id)
    .bind(ids)
    .bind(usernames)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}
