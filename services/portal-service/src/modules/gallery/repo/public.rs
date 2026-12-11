use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{AlbumSummaryDto, GalleryPhotoDto};
use super::VISIBLE_WHERE;
use crate::shared::visibility::PUBLIC_MEDIA_PATH;

#[derive(FromRow)]
pub(super) struct PublicAlbumDbRow {
    id: Uuid,
    title: String,
    slug: String,
    description: Option<String>,
    event_date: jiff_sqlx::Date,
    cover_file_id: Option<Uuid>,
    photo_count: i64,
    published_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct PublicPhotoDbRow {
    id: Uuid,
    file_id: Uuid,
    caption: Option<String>,
    alt_text: String,
    display_order: i32,
}

impl PublicAlbumDbRow {
    pub(super) fn into_dto(self) -> AlbumSummaryDto {
        AlbumSummaryDto {
            id: self.id,
            title: self.title,
            slug: self.slug,
            description: self.description,
            event_date: self.event_date.to_jiff(),
            cover_image_url: self
                .cover_file_id
                .map(|fid| format!("{PUBLIC_MEDIA_PATH}/{fid}")),
            photo_count: self.photo_count,
            published_at: self.published_at.to_jiff(),
        }
    }
}

pub(super) const SELECT_PUBLIC_ALBUM: &str = "
   a.id,
   a.title,
   a.slug,
   a.description,
   a.event_date,
   a.cover_file_id,
   (SELECT COUNT(*) FROM portal_gallery_photos ph WHERE ph.album_id = a.id) AS photo_count,
   a.published_at ";

pub(crate) async fn find_public_albums(
    pool: &PgPool,
    now: Timestamp,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AlbumSummaryDto>, i64), AppError> {
    let count_sql = format!("SELECT COUNT(*) FROM portal_gallery_albums a WHERE {VISIBLE_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_one(pool)
        .await?;

    let list_sql = format!(
        "SELECT {SELECT_PUBLIC_ALBUM}
         FROM portal_gallery_albums a
         WHERE {VISIBLE_WHERE}
         ORDER BY a.event_date DESC, a.id ASC
         LIMIT $2 OFFSET $3"
    );
    let rows: Vec<PublicAlbumDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    Ok((
        rows.into_iter().map(PublicAlbumDbRow::into_dto).collect(),
        total,
    ))
}

pub(crate) async fn find_public_album_by_slug(
    pool: &PgPool,
    slug: &str,
    now: Timestamp,
) -> Result<Option<AlbumSummaryDto>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PUBLIC_ALBUM}
         FROM portal_gallery_albums a
         WHERE {VISIBLE_WHERE} AND a.slug = $2"
    );
    let row: Option<PublicAlbumDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(PublicAlbumDbRow::into_dto))
}

pub(crate) async fn find_public_album_photos(
    pool: &PgPool,
    album_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<(Vec<GalleryPhotoDto>, i64), AppError> {
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM portal_gallery_photos WHERE album_id = $1")
            .bind(album_id)
            .fetch_one(pool)
            .await?;

    let rows: Vec<PublicPhotoDbRow> = sqlx::query_as(
        "SELECT id, file_id, caption, alt_text, display_order
         FROM portal_gallery_photos
         WHERE album_id = $1
         ORDER BY display_order ASC, id ASC
         LIMIT $2 OFFSET $3",
    )
    .bind(album_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(|r| GalleryPhotoDto {
            id: r.id,
            image_url: format!("{PUBLIC_MEDIA_PATH}/{}", r.file_id),
            caption: r.caption,
            alt_text: r.alt_text,
            display_order: r.display_order,
        })
        .collect();
    Ok((items, total))
}
