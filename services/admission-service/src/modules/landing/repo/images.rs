use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::landing::domain::LandingImageRow;

const SELECT_IMAGE_COLUMNS: &str = "\
    SELECT id, file_key, mime_type, width, height, size_bytes, created_at, created_by_id \
    FROM admission_landing_images";

#[derive(Debug, FromRow)]
struct LandingImageDbRow {
    id: Uuid,
    file_key: String,
    mime_type: String,
    width: i32,
    height: i32,
    size_bytes: i32,
    created_at: DateTime<Utc>,
    created_by_id: Uuid,
}

impl From<LandingImageDbRow> for LandingImageRow {
    fn from(row: LandingImageDbRow) -> Self {
        Self {
            id: row.id,
            file_key: row.file_key,
            mime_type: row.mime_type,
            width: row.width,
            height: row.height,
            size_bytes: row.size_bytes,
            created_at: row.created_at,
            created_by_id: row.created_by_id,
        }
    }
}

pub(in crate::modules::landing) struct CreateLandingImageRecord<'a> {
    pub file_key: &'a str,
    pub mime_type: &'a str,
    pub width: i32,
    pub height: i32,
    pub size_bytes: i32,
    pub created_by_id: Uuid,
}

pub(in crate::modules::landing) async fn find_image(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<LandingImageRow>, AppError> {
    let sql = format!("{SELECT_IMAGE_COLUMNS} WHERE id = $1");
    let row: Option<LandingImageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(LandingImageRow::from))
}

pub(in crate::modules::landing) async fn find_images_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<LandingImageRow>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!("{SELECT_IMAGE_COLUMNS} WHERE id = ANY($1)");
    let rows: Vec<LandingImageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(LandingImageRow::from).collect())
}

pub(in crate::modules::landing) async fn find_all_images(
    pool: &PgPool,
) -> Result<Vec<LandingImageRow>, AppError> {
    let rows: Vec<LandingImageDbRow> = sqlx::query_as(SELECT_IMAGE_COLUMNS).fetch_all(pool).await?;
    Ok(rows.into_iter().map(LandingImageRow::from).collect())
}

pub(in crate::modules::landing) async fn create_image(
    pool: &PgPool,
    input: &CreateLandingImageRecord<'_>,
) -> Result<LandingImageRow, AppError> {
    let id = Uuid::new_v4();
    let row: LandingImageDbRow = sqlx::query_as(
        "INSERT INTO admission_landing_images (id, file_key, mime_type, width, height, size_bytes, created_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, file_key, mime_type, width, height, size_bytes, created_at, created_by_id",
    )
    .bind(id)
    .bind(input.file_key)
    .bind(input.mime_type)
    .bind(input.width)
    .bind(input.height)
    .bind(input.size_bytes)
    .bind(input.created_by_id)
    .fetch_one(pool)
    .await?;
    Ok(LandingImageRow::from(row))
}

pub(in crate::modules::landing) async fn delete_images(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<(), AppError> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query("DELETE FROM admission_landing_images WHERE id = ANY($1)")
        .bind(ids)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn creates_queries_and_deletes_landing_images(pool: PgPool) -> TestResult {
        let user_id = Uuid::new_v4();
        let img = create_image(
            &pool,
            &CreateLandingImageRecord {
                file_key: "admission-landing/a.png",
                mime_type: "image/png",
                width: 800,
                height: 600,
                size_bytes: 1234,
                created_by_id: user_id,
            },
        )
        .await?;
        assert_eq!(img.mime_type, "image/png");
        assert!(find_image(&pool, img.id).await?.is_some());
        assert_eq!(
            find_images_by_ids(&pool, &[img.id, Uuid::new_v4()])
                .await?
                .len(),
            1
        );
        assert_eq!(find_all_images(&pool).await?.len(), 1);
        delete_images(&pool, &[img.id]).await?;
        assert!(find_image(&pool, img.id).await?.is_none());
        Ok(())
    }
}
