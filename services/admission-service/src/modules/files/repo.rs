use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::domain::{FileRow, SaveFileRecordInput, ServableFile};

#[derive(Debug, FromRow)]
struct FileDbRow {
    id: Uuid,
    category_id: Option<Uuid>,
    uploaded_by: Option<Uuid>,
    application_id: Option<Uuid>,
    filename: String,
    original_name: String,
    mime_type: String,
    size_bytes: i32,
    storage_key: String,
    created_at: DateTime<Utc>,
}

impl From<FileDbRow> for FileRow {
    fn from(row: FileDbRow) -> Self {
        Self {
            id: row.id,
            category_id: row.category_id,
            uploaded_by: row.uploaded_by,
            application_id: row.application_id,
            filename: row.filename,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            storage_key: row.storage_key,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ServableDbRow {
    id: Uuid,
    original_name: String,
    mime_type: String,
    storage_key: String,
}

pub(super) async fn find_servable(
    pool: &PgPool,
    file_id: Uuid,
) -> Result<Option<ServableFile>, AppError> {
    let row: Option<ServableDbRow> = sqlx::query_as(
        "SELECT id, original_name, mime_type, storage_key \
         FROM files \
         WHERE id = $1 AND deleted_at IS NULL \
           AND ( \
             application_id IS NOT NULL \
             OR EXISTS (SELECT 1 FROM admission_documents d WHERE d.file_id = files.id) \
             OR EXISTS (SELECT 1 FROM admission_payments p WHERE p.proof_file_id = files.id) \
             OR EXISTS (SELECT 1 FROM admission_achievements a WHERE a.file_id = files.id) \
             OR EXISTS (SELECT 1 FROM admission_scholarships s WHERE s.file_id = files.id) \
           )",
    )
    .bind(file_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|item| ServableFile {
        id: item.id,
        original_name: item.original_name,
        mime_type: item.mime_type,
        storage_key: item.storage_key,
    }))
}

pub async fn save_file_record<'e, E>(
    executor: E,
    input: &SaveFileRecordInput,
) -> Result<FileRow, AppError>
where
    E: PgExecutor<'e>,
{
    let row: FileDbRow = sqlx::query_as(
        "INSERT INTO files \
            (id, uploaded_by, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING id, category_id, uploaded_by, application_id, filename, original_name, mime_type, size_bytes, storage_key, created_at",
    )
    .bind(Uuid::new_v4())
    .bind(input.uploaded_by)
    .bind(input.application_id)
    .bind(&input.filename)
    .bind(&input.original_name)
    .bind(&input.mime_type)
    .bind(input.size_bytes)
    .bind(&input.storage_key)
    .fetch_one(executor)
    .await?;

    Ok(FileRow::from(row))
}

pub async fn count_application_files<'e, E>(
    executor: E,
    application_id: Uuid,
) -> Result<i64, AppError>
where
    E: PgExecutor<'e>,
{
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM files WHERE application_id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_one(executor)
    .await?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn find_servable_rejects_unlinked_and_deleted_files(pool: PgPool) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).ok_or("date")?;
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("date")?;

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel 1', 'F1', $2, $3, $4, 10, 100000)",
        )
        .bind(wave_id)
        .bind(ay_id)
        .bind(start)
        .bind(end)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name) \
             VALUES ($1, $2, $3, 'F1-0001', 'A')",
        )
        .bind(app_id)
        .bind(user_id)
        .bind(wave_id)
        .execute(&pool)
        .await?;

        let saved = save_file_record(
            &pool,
            &SaveFileRecordInput {
                uploaded_by: Some(user_id),
                application_id: Some(app_id),
                filename: "kk.pdf".to_owned(),
                original_name: "kk.pdf".to_owned(),
                mime_type: "application/pdf".to_owned(),
                size_bytes: 120,
                storage_key: "admission/documents/kk.pdf".to_owned(),
            },
        )
        .await?;
        assert_eq!(count_application_files(&pool, app_id).await?, 1);
        assert!(find_servable(&pool, saved.id).await?.is_some());

        let unlinked = save_file_record(
            &pool,
            &SaveFileRecordInput {
                uploaded_by: Some(user_id),
                application_id: None,
                filename: "u.pdf".to_owned(),
                original_name: "u.pdf".to_owned(),
                mime_type: "application/pdf".to_owned(),
                size_bytes: 50,
                storage_key: "admission/documents/u.pdf".to_owned(),
            },
        )
        .await?;
        assert!(find_servable(&pool, unlinked.id).await?.is_none());

        sqlx::query("UPDATE files SET deleted_at = NOW() WHERE id = $1")
            .bind(saved.id)
            .execute(&pool)
            .await?;
        assert!(find_servable(&pool, saved.id).await?.is_none());
        assert_eq!(count_application_files(&pool, app_id).await?, 0);
        Ok(())
    }
}
