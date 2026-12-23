use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::NormalizedScoreRow;
use super::repo_homeroom::sync_homeroom_records_tx;
use crate::shared::classroom_lock::{ClassScope, class_locked, is_class_locked_tx};
use crate::shared::types::PredicateLetter;

pub(crate) struct StoredScore {
    pub grade: Option<PredicateLetter>,
    pub description: Option<String>,
}

#[derive(sqlx::FromRow)]
struct ScoredCountRow {
    extracurricular_id: Uuid,
    scored_count: i64,
}

#[derive(sqlx::FromRow)]
struct RawScoreRow {
    enrollment_id: Uuid,
    grade: Option<String>,
    description: Option<String>,
}

pub(crate) async fn count_scored_by_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<HashMap<Uuid, i64>, AppError> {
    let rows: Vec<ScoredCountRow> = sqlx::query_as(
        "SELECT extracurricular_id, COUNT(*)::BIGINT AS scored_count \
         FROM extracurricular_scores \
         WHERE semester_id = $1 AND (grade IS NOT NULL OR description IS NOT NULL) \
         GROUP BY extracurricular_id",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.extracurricular_id, row.scored_count))
        .collect())
}

pub(crate) async fn list_scores(
    executor: impl PgExecutor<'_>,
    extracurricular_id: Uuid,
    semester_id: Uuid,
) -> Result<HashMap<Uuid, StoredScore>, AppError> {
    let rows: Vec<RawScoreRow> = sqlx::query_as(
        "SELECT enrollment_id, grade, description \
         FROM extracurricular_scores \
         WHERE extracurricular_id = $1 AND semester_id = $2",
    )
    .bind(extracurricular_id)
    .bind(semester_id)
    .fetch_all(executor)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        let grade = row
            .grade
            .as_deref()
            .map(PredicateLetter::from_db)
            .transpose()?;
        out.insert(
            row.enrollment_id,
            StoredScore {
                grade,
                description: row.description,
            },
        );
    }
    Ok(out)
}

async fn apply_score_row(
    tx: &mut Transaction<'_, Postgres>,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    row: &NormalizedScoreRow,
) -> Result<(), AppError> {
    if row.grade.is_none() && row.description.is_none() {
        sqlx::query(
            "DELETE FROM extracurricular_scores \
             WHERE extracurricular_id = $1 AND enrollment_id = $2",
        )
        .bind(extracurricular_id)
        .bind(row.enrollment_id)
        .execute(&mut **tx)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO extracurricular_scores \
                 (extracurricular_id, enrollment_id, semester_id, grade, description, updated_at) \
             VALUES ($1, $2, $3, $4, $5, NOW()) \
             ON CONFLICT (extracurricular_id, enrollment_id) DO UPDATE SET \
                 semester_id = EXCLUDED.semester_id, \
                 grade = EXCLUDED.grade, \
                 description = EXCLUDED.description, \
                 updated_at = NOW()",
        )
        .bind(extracurricular_id)
        .bind(row.enrollment_id)
        .bind(semester_id)
        .bind(row.grade.map(PredicateLetter::as_str))
        .bind(row.description.as_deref())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn keep_writable_rows_tx<'a>(
    tx: &mut Transaction<'_, Postgres>,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    classes: &[ClassScope],
    rows: &'a [NormalizedScoreRow],
) -> Result<Vec<&'a NormalizedScoreRow>, AppError> {
    let mut open: HashSet<Uuid> = HashSet::with_capacity(rows.len());
    let mut known: HashSet<Uuid> = HashSet::with_capacity(rows.len());
    for class in classes {
        let is_locked = is_class_locked_tx(tx, class).await?;
        known.extend(&class.roster);
        if !is_locked {
            open.extend(&class.roster);
        }
    }
    let stored = list_scores(&mut **tx, extracurricular_id, semester_id).await?;
    let mut writable = Vec::with_capacity(rows.len());
    for row in rows {
        if open.contains(&row.enrollment_id) {
            writable.push(row);
            continue;
        }
        let current = stored.get(&row.enrollment_id);
        let is_unchanged = current.and_then(|score| score.grade) == row.grade
            && current.and_then(|score| score.description.as_ref()) == row.description.as_ref();
        if is_unchanged {
            continue;
        }
        return Err(if known.contains(&row.enrollment_id) {
            class_locked()
        } else {
            AppError::bad_request("Sebagian santri tidak lagi aktif di semester ini")
        });
    }
    Ok(writable)
}

pub(crate) async fn save_scores_and_sync_homeroom_tx(
    pool: &PgPool,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    roster_name: &str,
    classes: &[ClassScope],
    rows: &[NormalizedScoreRow],
) -> Result<(), AppError> {
    if rows.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    let writable =
        keep_writable_rows_tx(&mut tx, extracurricular_id, semester_id, classes, rows).await?;
    for row in &writable {
        apply_score_row(&mut tx, extracurricular_id, semester_id, row).await?;
    }
    sync_homeroom_records_tx(&mut tx, roster_name, &writable).await?;
    tx.commit().await?;
    Ok(())
}
