use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{PostTagDto, PostTagRefDto, ValidatedTag};
use super::map_slug_conflict;

#[derive(FromRow)]
struct TagDbRow {
    id: Uuid,
    name: String,
    slug: String,
}

impl From<TagDbRow> for PostTagDto {
    fn from(row: TagDbRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            slug: row.slug,
        }
    }
}

impl From<TagDbRow> for PostTagRefDto {
    fn from(row: TagDbRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            slug: row.slug,
        }
    }
}

pub(crate) async fn list_tags(
    pool: &PgPool,
    search_pattern: Option<&str>,
) -> Result<Vec<PostTagDto>, AppError> {
    let rows: Vec<TagDbRow> = sqlx::query_as(
        "SELECT id, name, slug
         FROM portal_tags
         WHERE ($1::text IS NULL OR name ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(search_pattern)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn insert_tag(pool: &PgPool, tag: &ValidatedTag) -> Result<PostTagDto, AppError> {
    let row: TagDbRow = sqlx::query_as(
        "INSERT INTO portal_tags (name, slug)
         VALUES ($1, $2)
         RETURNING id, name, slug",
    )
    .bind(&tag.name)
    .bind(&tag.slug)
    .fetch_one(pool)
    .await
    .map_err(|err| map_slug_conflict(err, "Tag dengan slug ini sudah ada"))?;
    Ok(row.into())
}

pub(crate) async fn rename_tag(
    pool: &PgPool,
    id: Uuid,
    name: &str,
) -> Result<Option<PostTagDto>, AppError> {
    let row: Option<TagDbRow> = sqlx::query_as(
        "UPDATE portal_tags
         SET name = $2
         WHERE id = $1
         RETURNING id, name, slug",
    )
    .bind(id)
    .bind(name)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn delete_tag(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let res = sqlx::query("DELETE FROM portal_tags WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn resolve_or_create_tags_tx(
    tx: &mut Transaction<'_, Postgres>,
    tags: &[ValidatedTag],
) -> Result<Vec<PostTagRefDto>, AppError> {
    if tags.is_empty() {
        return Ok(Vec::new());
    }
    let mut sorted: Vec<&ValidatedTag> = tags.iter().collect();
    sorted.sort_by(|a, b| a.slug.cmp(&b.slug));
    let names: Vec<&str> = sorted.iter().map(|t| t.name.as_str()).collect();
    let slugs: Vec<&str> = sorted.iter().map(|t| t.slug.as_str()).collect();
    sqlx::query(
        "INSERT INTO portal_tags (name, slug)
         SELECT u.name, u.slug
         FROM UNNEST($1::varchar[], $2::varchar[]) AS u(name, slug)
         ON CONFLICT (slug) DO NOTHING",
    )
    .bind(&names)
    .bind(&slugs)
    .execute(&mut **tx)
    .await?;

    let rows: Vec<TagDbRow> = sqlx::query_as(
        "SELECT id, name, slug
         FROM portal_tags
         WHERE slug = ANY($1)
         ORDER BY name ASC, id ASC",
    )
    .bind(&slugs)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn set_post_tags_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_id: Uuid,
    tag_ids: &[Uuid],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM portal_post_tags WHERE post_id = $1")
        .bind(post_id)
        .execute(&mut **tx)
        .await?;
    if tag_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO portal_post_tags (post_id, tag_id)
         SELECT $1, t_id
         FROM UNNEST($2::uuid[]) AS t_id
         ON CONFLICT (post_id, tag_id) DO NOTHING",
    )
    .bind(post_id)
    .bind(tag_ids)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
