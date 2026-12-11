use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_files::domain::ExamFileRecord;

#[derive(FromRow)]
struct ExamFileRow {
    id: Uuid,
    storage_key: String,
    mime_type: String,
    size_bytes: i32,
    original_name: String,
    uploaded_by_id: Uuid,
    created_at: DateTime<Utc>,
}

impl From<ExamFileRow> for ExamFileRecord {
    fn from(row: ExamFileRow) -> Self {
        Self {
            id: row.id,
            storage_key: row.storage_key,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            original_name: row.original_name,
            uploaded_by_id: row.uploaded_by_id,
            created_at: row.created_at,
        }
    }
}

pub(super) struct NewExamFile<'a> {
    pub id: Uuid,
    pub storage_key: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i32,
    pub original_name: &'a str,
    pub uploaded_by_id: Uuid,
}

pub(super) async fn insert(
    pool: &PgPool,
    input: &NewExamFile<'_>,
) -> Result<ExamFileRecord, ExamError> {
    let row: ExamFileRow = sqlx::query_as(
        "INSERT INTO exam_files (id, storage_key, mime_type, size_bytes, original_name, uploaded_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, storage_key, mime_type, size_bytes, original_name, uploaded_by_id, created_at",
    )
    .bind(input.id)
    .bind(input.storage_key)
    .bind(input.mime_type)
    .bind(input.size_bytes)
    .bind(input.original_name)
    .bind(input.uploaded_by_id)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub(super) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamFileRecord>, ExamError> {
    let row: Option<ExamFileRow> = sqlx::query_as(
        "SELECT id, storage_key, mime_type, size_bytes, original_name, uploaded_by_id, created_at \
         FROM exam_files \
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn inserts_finds_and_enforces_unique_storage_key(pool: PgPool) -> TestResult {
        let id = Uuid::new_v4();
        let actor = Uuid::new_v4();
        let key = format!("exam/questions/{id}");
        let created = insert(
            &pool,
            &NewExamFile {
                id,
                storage_key: &key,
                mime_type: "image/png",
                size_bytes: 64,
                original_name: "soal.png",
                uploaded_by_id: actor,
            },
        )
        .await?;
        assert_eq!(created.id, id);
        assert_eq!(created.storage_key, key);
        assert_eq!(created.mime_type, "image/png");
        assert_eq!(created.size_bytes, 64);
        assert_eq!(created.original_name, "soal.png");
        assert_eq!(created.uploaded_by_id, actor);

        let found = find_by_id(&pool, id).await?.ok_or("expected record")?;
        assert_eq!(found, created);
        assert!(find_by_id(&pool, Uuid::new_v4()).await?.is_none());

        let dup = insert(
            &pool,
            &NewExamFile {
                id: Uuid::new_v4(),
                storage_key: &key,
                mime_type: "image/png",
                size_bytes: 64,
                original_name: "dup.png",
                uploaded_by_id: actor,
            },
        )
        .await
        .err()
        .ok_or("expected conflict")?;
        assert_eq!(dup.status_code(), StatusCode::CONFLICT);
        Ok(())
    }
}
