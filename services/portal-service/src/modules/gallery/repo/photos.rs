use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::PhotoRecord;
use super::PhotoDbRow;

pub(crate) async fn find_album_photos(
    pool: &PgPool,
    album_id: Uuid,
    limit: i64,
) -> Result<Vec<PhotoRecord>, AppError> {
    let rows: Vec<PhotoDbRow> = sqlx::query_as(
        "SELECT id, album_id, file_id, caption, alt_text, display_order, created_at
         FROM portal_gallery_photos
         WHERE album_id = $1
         ORDER BY display_order ASC, id ASC
         LIMIT $2",
    )
    .bind(album_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(PhotoDbRow::into_record).collect())
}

pub(crate) async fn find_album_photo_file_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT file_id
         FROM portal_gallery_photos
         WHERE album_id = $1
         ORDER BY display_order ASC, id ASC",
    )
    .bind(album_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(ids)
}

pub(crate) async fn find_album_photo_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM portal_gallery_photos WHERE album_id = $1")
            .bind(album_id)
            .fetch_all(&mut **tx)
            .await?;
    Ok(ids)
}

pub(crate) async fn next_photo_display_order_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
) -> Result<i32, AppError> {
    let next: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(display_order), -1) + 1
         FROM portal_gallery_photos
         WHERE album_id = $1",
    )
    .bind(album_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(next)
}

pub(crate) async fn insert_album_photo_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
    file_id: Uuid,
    caption: Option<&str>,
    alt_text: &str,
    display_order: i32,
) -> Result<PhotoRecord, AppError> {
    let row: PhotoDbRow = sqlx::query_as(
        "INSERT INTO portal_gallery_photos (album_id, file_id, caption, alt_text, display_order)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, album_id, file_id, caption, alt_text, display_order, created_at",
    )
    .bind(album_id)
    .bind(file_id)
    .bind(caption)
    .bind(alt_text)
    .bind(display_order)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.into_record())
}

pub(crate) async fn reorder_album_photos_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
    photo_ids: &[Uuid],
    orders: &[i32],
) -> Result<(), AppError> {
    if photo_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE portal_gallery_photos AS p
         SET display_order = u.ord
         FROM UNNEST($2::uuid[], $3::int4[]) AS u(photo_id, ord)
         WHERE p.album_id = $1 AND p.id = u.photo_id",
    )
    .bind(album_id)
    .bind(photo_ids)
    .bind(orders)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn update_album_photo_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
    photo_id: Uuid,
    caption: &PatchField<String>,
    alt_text: Option<&str>,
) -> Result<Option<PhotoRecord>, AppError> {
    let (update_caption, caption_value) = match caption {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(value.as_str())),
    };
    let row: Option<PhotoDbRow> = sqlx::query_as(
        "UPDATE portal_gallery_photos
         SET caption = CASE WHEN $3 THEN $4 ELSE caption END,
             alt_text = COALESCE($5, alt_text)
         WHERE album_id = $1 AND id = $2
         RETURNING id, album_id, file_id, caption, alt_text, display_order, created_at",
    )
    .bind(album_id)
    .bind(photo_id)
    .bind(update_caption)
    .bind(caption_value)
    .bind(alt_text)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(PhotoDbRow::into_record))
}

pub(crate) async fn delete_album_photo_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
    photo_id: Uuid,
) -> Result<bool, AppError> {
    let res = sqlx::query("DELETE FROM portal_gallery_photos WHERE album_id = $1 AND id = $2")
        .bind(album_id)
        .bind(photo_id)
        .execute(&mut **tx)
        .await?;
    Ok(res.rows_affected() > 0)
}
