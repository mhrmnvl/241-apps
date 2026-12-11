use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    PostCategoryDto, PublicPostCategoryDto, ValidatedCategoryCreate, ValidatedCategoryUpdate,
};
use super::map_slug_conflict;

type CategoryTuple = (Uuid, String, String, Option<String>, bool, i32);
type PublicCategoryTuple = (Uuid, String, String, Option<String>, bool, i32, i64);

fn to_category_dto(
    (id, name, slug, description, is_active, display_order): CategoryTuple,
) -> PostCategoryDto {
    PostCategoryDto {
        id,
        name,
        slug,
        description,
        is_active,
        display_order,
    }
}

fn to_public_category_dto(
    (id, name, slug, description, is_active, display_order, published_count): PublicCategoryTuple,
) -> PublicPostCategoryDto {
    PublicPostCategoryDto {
        id,
        name,
        slug,
        description,
        is_active,
        display_order,
        published_count,
    }
}

fn patch_str_parts(field: &PatchField<String>) -> (i16, Option<&str>) {
    match field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(value) => (1, Some(value.as_str())),
        PatchField::Clear => (2, None),
    }
}

pub(crate) async fn list_categories(pool: &PgPool) -> Result<Vec<PostCategoryDto>, AppError> {
    let rows: Vec<CategoryTuple> = sqlx::query_as(
        "SELECT id, name, slug, description, is_active, display_order
         FROM portal_post_categories
         WHERE deleted_at IS NULL
         ORDER BY display_order ASC, name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(to_category_dto).collect())
}

pub(crate) async fn list_public_categories(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<PublicPostCategoryDto>, AppError> {
    let rows: Vec<PublicCategoryTuple> = sqlx::query_as(
        "SELECT
           c.id,
           c.name,
           c.slug,
           c.description,
           c.is_active,
           c.display_order,
           COUNT(p.id) AS published_count
         FROM portal_post_categories c
         LEFT JOIN portal_posts p
           ON p.category_id = c.id
          AND p.deleted_at IS NULL
          AND p.status IN ('SCHEDULED', 'PUBLISHED')
          AND p.published_at IS NOT NULL
          AND p.published_at <= $1
         WHERE c.deleted_at IS NULL
           AND c.is_active = TRUE
         GROUP BY c.id, c.name, c.slug, c.description, c.is_active, c.display_order
         ORDER BY c.display_order ASC, c.name ASC, c.id ASC",
    )
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(to_public_category_dto).collect())
}

pub(crate) async fn insert_category(
    pool: &PgPool,
    input: &ValidatedCategoryCreate,
) -> Result<PostCategoryDto, AppError> {
    let row: CategoryTuple = sqlx::query_as(
        "INSERT INTO portal_post_categories (name, slug, description, is_active, display_order)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, name, slug, description, is_active, display_order",
    )
    .bind(&input.name)
    .bind(&input.slug)
    .bind(&input.description)
    .bind(input.is_active)
    .bind(input.display_order)
    .fetch_one(pool)
    .await
    .map_err(|err| map_slug_conflict(err, "Slug kategori sudah digunakan"))?;
    Ok(to_category_dto(row))
}

pub(crate) async fn update_category(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedCategoryUpdate,
) -> Result<Option<PostCategoryDto>, AppError> {
    let (desc_mode, desc_val) = patch_str_parts(&input.description);
    let row: Option<CategoryTuple> = sqlx::query_as(
        "UPDATE portal_post_categories
         SET name = COALESCE($2, name),
             slug = COALESCE($3, slug),
             description = CASE
                 WHEN $4 = 0 THEN description
                 WHEN $4 = 1 THEN $5
                 ELSE NULL
             END,
             is_active = COALESCE($6, is_active),
             display_order = COALESCE($7, display_order),
             updated_at = NOW()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, slug, description, is_active, display_order",
    )
    .bind(id)
    .bind(input.name.as_deref())
    .bind(input.slug.as_deref())
    .bind(desc_mode)
    .bind(desc_val)
    .bind(input.is_active)
    .bind(input.display_order)
    .fetch_optional(pool)
    .await
    .map_err(|err| map_slug_conflict(err, "Slug kategori sudah digunakan"))?;
    Ok(row.map(to_category_dto))
}

pub(crate) async fn lock_active_category_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<bool, AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM portal_post_categories WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(found.is_some())
}

pub(crate) async fn count_and_sample_category_posts_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(i64, Vec<String>), AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM portal_posts WHERE category_id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if count == 0 {
        return Ok((0, Vec::new()));
    }
    let sample_titles: Vec<String> = sqlx::query_scalar(
        "SELECT title
         FROM portal_posts
         WHERE category_id = $1 AND deleted_at IS NULL
         ORDER BY updated_at DESC, id ASC
         LIMIT 5",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    Ok((count, sample_titles))
}

pub(crate) async fn soft_delete_category_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: Timestamp,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE portal_post_categories
         SET deleted_at = $2, updated_at = $2
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(&mut **tx)
    .await?;
    Ok(())
}
