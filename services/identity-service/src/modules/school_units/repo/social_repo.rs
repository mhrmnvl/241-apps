use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::school_units::sub_domain::{
    SchoolUnitSocialMediaDetailDto, SchoolUnitSocialMediaItemResponseDto, SocialMediaPlatformDto,
};

#[derive(FromRow)]
struct SocialDetailRow {
    id: Uuid,
    social_media_id: Uuid,
    username: Option<String>,
    platform_name: String,
    base_url: String,
}

#[derive(FromRow)]
struct SocialLinkRow {
    id: Uuid,
    school_unit_id: Uuid,
    social_media_id: Uuid,
    username: Option<String>,
}

impl From<SocialLinkRow> for SchoolUnitSocialMediaItemResponseDto {
    fn from(r: SocialLinkRow) -> Self {
        Self {
            id: r.id.to_string(),
            school_unit_id: r.school_unit_id.to_string(),
            social_media_id: r.social_media_id.to_string(),
            username: r.username,
        }
    }
}

pub async fn list_unit_socials_detailed(
    pool: &PgPool,
    unit_id: Uuid,
) -> Result<Vec<SchoolUnitSocialMediaDetailDto>, AppError> {
    let rows: Vec<SocialDetailRow> = sqlx::query_as(
        "SELECT susm.id, susm.social_media_id, susm.username,
                sm.name AS platform_name, sm.base_url
         FROM school_unit_social_medias susm
         JOIN social_medias sm ON sm.id = susm.social_media_id
         WHERE susm.school_unit_id = $1
           AND susm.deleted_at IS NULL
           AND sm.deleted_at IS NULL
         ORDER BY sm.name ASC, susm.id ASC",
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| SchoolUnitSocialMediaDetailDto {
            id: r.id.to_string(),
            social_media_id: r.social_media_id.to_string(),
            username: r.username,
            social_media: SocialMediaPlatformDto {
                id: r.social_media_id.to_string(),
                name: r.platform_name,
                base_url: r.base_url,
            },
        })
        .collect())
}

pub async fn list_unit_social_links(
    pool: &PgPool,
    unit_id: Uuid,
) -> Result<Vec<SchoolUnitSocialMediaItemResponseDto>, AppError> {
    let rows: Vec<SocialLinkRow> = sqlx::query_as(
        "SELECT id, school_unit_id, social_media_id, username
         FROM school_unit_social_medias
         WHERE school_unit_id = $1 AND deleted_at IS NULL
         ORDER BY id ASC",
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn social_platform_exists(pool: &PgPool, platform_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM social_medias WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(platform_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub async fn social_link_exists(
    pool: &PgPool,
    unit_id: Uuid,
    platform_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM school_unit_social_medias
            WHERE school_unit_id = $1 AND social_media_id = $2 AND deleted_at IS NULL
         )",
    )
    .bind(unit_id)
    .bind(platform_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub async fn create_social_link(
    pool: &PgPool,
    unit_id: Uuid,
    platform_id: Uuid,
    username: Option<&str>,
) -> Result<SchoolUnitSocialMediaItemResponseDto, AppError> {
    let row: SocialLinkRow = sqlx::query_as(
        "INSERT INTO school_unit_social_medias (school_unit_id, social_media_id, username)
         VALUES ($1, $2, $3)
         RETURNING id, school_unit_id, social_media_id, username",
    )
    .bind(unit_id)
    .bind(platform_id)
    .bind(username)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub async fn update_social_link(
    pool: &PgPool,
    id: Uuid,
    username: &PatchField<String>,
) -> Result<Option<SchoolUnitSocialMediaItemResponseDto>, AppError> {
    let (set_u, u_val) = match username {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(v) => (true, Some(v.as_str())),
    };
    let row: Option<SocialLinkRow> = sqlx::query_as(
        "UPDATE school_unit_social_medias
         SET username = CASE WHEN $2 THEN $3 ELSE username END
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, school_unit_id, social_media_id, username",
    )
    .bind(id)
    .bind(set_u)
    .bind(u_val)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn soft_delete_social_link(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let affected = sqlx::query(
        "UPDATE school_unit_social_medias SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(affected > 0)
}
