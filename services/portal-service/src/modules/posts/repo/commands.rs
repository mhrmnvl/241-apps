use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::PostRecord;
use super::{PostDbRow, SELECT_POST_JOIN_CATEGORY};
use crate::shared::unique_slug::map_slug_conflict;
use crate::shared::visibility::PostType;

pub(crate) struct InsertPostParams<'a> {
    pub post_type: PostType,
    pub title: &'a str,
    pub slug: &'a str,
    pub summary: &'a str,
    pub body: &'a str,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<&'a str>,
    pub category_id: Option<Uuid>,
    pub expires_at: Option<Timestamp>,
    pub attachment_file_id: Option<Uuid>,
    pub meta_title: Option<&'a str>,
    pub meta_description: Option<&'a str>,
    pub author_id: Uuid,
}

pub(crate) struct UpdatePostParams<'a> {
    pub id: Uuid,
    pub expected_version: i32,
    pub title: &'a str,
    pub slug: &'a str,
    pub summary: &'a str,
    pub body: &'a str,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<&'a str>,
    pub category_id: Option<Uuid>,
    pub expires_at: Option<Timestamp>,
    pub attachment_file_id: Option<Uuid>,
    pub meta_title: Option<&'a str>,
    pub meta_description: Option<&'a str>,
    pub now: Timestamp,
}

pub(crate) async fn category_is_active_tx(
    tx: &mut Transaction<'_, Postgres>,
    category_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
           SELECT 1 FROM portal_post_categories WHERE id = $1 AND deleted_at IS NULL
         )",
    )
    .bind(category_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}

pub(crate) async fn insert_post_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertPostParams<'_>,
) -> Result<Uuid, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_posts (
           type, title, slug, summary, body,
           cover_file_id, cover_alt_text, category_id,
           expires_at, attachment_file_id, meta_title, meta_description, author_id
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING id",
    )
    .bind(params.post_type.as_str())
    .bind(params.title)
    .bind(params.slug)
    .bind(params.summary)
    .bind(params.body)
    .bind(params.cover_file_id)
    .bind(params.cover_alt_text)
    .bind(params.category_id)
    .bind((params.expires_at).map(jiff_sqlx::Timestamp::from))
    .bind(params.attachment_file_id)
    .bind(params.meta_title)
    .bind(params.meta_description)
    .bind(params.author_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    Ok(id)
}

pub(crate) async fn lock_active_post_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PostRecord>, AppError> {
    let sql = format!(
        "{SELECT_POST_JOIN_CATEGORY}
         WHERE p.id = $1 AND p.deleted_at IS NULL
         FOR UPDATE OF p"
    );
    let row: Option<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(PostDbRow::into_record).transpose()
}

pub(crate) async fn find_post_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PostRecord>, AppError> {
    let sql = format!("{SELECT_POST_JOIN_CATEGORY} WHERE p.id = $1 AND p.deleted_at IS NULL");
    let row: Option<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(PostDbRow::into_record).transpose()
}

pub(crate) async fn update_post_fields_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: UpdatePostParams<'_>,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_posts
         SET title = $3,
             slug = $4,
             summary = $5,
             body = $6,
             cover_file_id = $7,
             cover_alt_text = $8,
             category_id = $9,
             expires_at = $10,
             attachment_file_id = $11,
             meta_title = $12,
             meta_description = $13,
             version = version + 1,
             updated_at = $14
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL",
    )
    .bind(params.id)
    .bind(params.expected_version)
    .bind(params.title)
    .bind(params.slug)
    .bind(params.summary)
    .bind(params.body)
    .bind(params.cover_file_id)
    .bind(params.cover_alt_text)
    .bind(params.category_id)
    .bind((params.expires_at).map(jiff_sqlx::Timestamp::from))
    .bind(params.attachment_file_id)
    .bind(params.meta_title)
    .bind(params.meta_description)
    .bind(jiff_sqlx::Timestamp::from(params.now))
    .execute(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    Ok(res.rows_affected() > 0)
}
