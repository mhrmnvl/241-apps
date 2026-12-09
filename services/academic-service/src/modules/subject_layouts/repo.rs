use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::subject_layouts::domain::{SubjectLayoutEntryDto, ValidatedSubjectLayoutEntry};

#[derive(FromRow)]
struct LayoutRow {
    subject_id: Uuid,
    parent_label: Option<String>,
    sort_order: i32,
}

impl From<LayoutRow> for SubjectLayoutEntryDto {
    fn from(row: LayoutRow) -> Self {
        Self {
            subject_id: row.subject_id,
            parent_label: row.parent_label,
            sort_order: row.sort_order,
        }
    }
}

pub(crate) async fn list_by_grade(
    pool: &PgPool,
    grade_id: Uuid,
) -> Result<Vec<SubjectLayoutEntryDto>, AppError> {
    let rows: Vec<LayoutRow> = sqlx::query_as(
        "SELECT subject_id, parent_label, sort_order
         FROM grade_subject_layouts
         WHERE grade_id = $1
         ORDER BY sort_order ASC, id ASC",
    )
    .bind(grade_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(SubjectLayoutEntryDto::from).collect())
}

async fn validate_grade_and_subjects_tx(
    tx: &mut Transaction<'_, Postgres>,
    grade_id: Uuid,
    subject_ids: &[Uuid],
) -> Result<(), AppError> {
    let grade_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM grades WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(grade_id)
    .fetch_one(&mut **tx)
    .await?;
    if !grade_exists {
        return Err(AppError::not_found("Tingkat tidak ditemukan"));
    }
    if subject_ids.is_empty() {
        return Ok(());
    }
    let known_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM subjects WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(subject_ids)
    .fetch_one(&mut **tx)
    .await?;
    let expected = i64::try_from(subject_ids.len()).unwrap_or(i64::MAX);
    if known_count != expected {
        return Err(AppError::bad_request("Ada mapel yang tidak ditemukan"));
    }
    Ok(())
}

async fn insert_entries_tx(
    tx: &mut Transaction<'_, Postgres>,
    grade_id: Uuid,
    subject_ids: &[Uuid],
    entries: &[ValidatedSubjectLayoutEntry],
) -> Result<(), AppError> {
    if entries.is_empty() {
        return Ok(());
    }
    let labels: Vec<Option<String>> = entries
        .iter()
        .map(|entry| entry.parent_label.clone())
        .collect();
    let orders: Vec<i32> = entries.iter().map(|entry| entry.sort_order).collect();
    sqlx::query(
        "INSERT INTO grade_subject_layouts (grade_id, subject_id, parent_label, sort_order)
         SELECT $1, subject_id, parent_label, sort_order
         FROM UNNEST($2::uuid[], $3::text[], $4::int4[])
             AS t(subject_id, parent_label, sort_order)",
    )
    .bind(grade_id)
    .bind(subject_ids)
    .bind(&labels)
    .bind(&orders)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn replace_for_grade_tx(
    pool: &PgPool,
    grade_id: Uuid,
    entries: &[ValidatedSubjectLayoutEntry],
) -> Result<Vec<SubjectLayoutEntryDto>, AppError> {
    let mut tx = pool.begin().await?;
    let subject_ids: Vec<Uuid> = entries.iter().map(|entry| entry.subject_id).collect();
    validate_grade_and_subjects_tx(&mut tx, grade_id, &subject_ids).await?;
    sqlx::query("DELETE FROM grade_subject_layouts WHERE grade_id = $1")
        .bind(grade_id)
        .execute(&mut *tx)
        .await?;
    insert_entries_tx(&mut tx, grade_id, &subject_ids, entries).await?;
    let rows: Vec<LayoutRow> = sqlx::query_as(
        "SELECT subject_id, parent_label, sort_order
         FROM grade_subject_layouts
         WHERE grade_id = $1
         ORDER BY sort_order ASC, id ASC",
    )
    .bind(grade_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(SubjectLayoutEntryDto::from).collect())
}
