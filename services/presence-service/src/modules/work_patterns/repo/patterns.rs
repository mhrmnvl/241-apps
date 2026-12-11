use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::ValidatedDayInput;
use super::super::http::dto::{WorkPatternDayDto, WorkPatternDto, WorkPatternWithDaysDto};
use super::{WorkPatternDayRow, WorkPatternRow};

const PATTERN_COLUMNS: &str = "id, name, is_default, grace_minutes, created_at, updated_at";
const DAY_COLUMNS: &str = "id, work_pattern_id, weekday, is_working_day, start_time, end_time";

fn map_pattern_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
        && db_err.constraint() == Some("work_patterns_single_default_key")
    {
        return AppError::conflict(
            "DEFAULT_PATTERN_EXISTS",
            "Sudah ada pola kerja default aktif; nonaktifkan pola default sebelumnya terlebih dahulu",
        );
    }
    AppError::from(err)
}

pub(in crate::modules::work_patterns) async fn list_with_days(
    pool: &PgPool,
) -> Result<Vec<WorkPatternWithDaysDto>, AppError> {
    let pattern_sql = format!(
        "SELECT {PATTERN_COLUMNS} FROM work_patterns \
         WHERE deleted_at IS NULL ORDER BY is_default DESC, name ASC, id ASC"
    );
    let patterns: Vec<WorkPatternRow> = sqlx::query_as(sqlx::AssertSqlSafe(pattern_sql))
        .fetch_all(pool)
        .await?;
    if patterns.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = patterns.iter().map(|p| p.id).collect();
    let day_sql = format!(
        "SELECT {DAY_COLUMNS} FROM work_pattern_days \
         WHERE work_pattern_id = ANY($1) ORDER BY work_pattern_id ASC, weekday ASC"
    );
    let day_rows: Vec<WorkPatternDayRow> = sqlx::query_as(sqlx::AssertSqlSafe(day_sql))
        .bind(&ids)
        .fetch_all(pool)
        .await?;
    let mut days_by_pattern: HashMap<Uuid, Vec<WorkPatternDayDto>> = HashMap::new();
    for day in day_rows {
        days_by_pattern
            .entry(day.work_pattern_id)
            .or_default()
            .push(WorkPatternDayDto::from(day));
    }
    Ok(patterns
        .into_iter()
        .map(|p| {
            let days = days_by_pattern.remove(&p.id).unwrap_or_default();
            p.into_with_days(days)
        })
        .collect())
}

async fn lock_active_pattern(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
) -> Result<bool, AppError> {
    let is_default: Option<bool> = sqlx::query_scalar(
        "SELECT is_default FROM work_patterns WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    is_default.ok_or_else(|| AppError::not_found("Pola kerja tidak ditemukan"))
}

pub(in crate::modules::work_patterns) async fn insert_pattern(
    pool: &PgPool,
    name: &str,
    grace_minutes: i32,
    is_default: bool,
) -> Result<WorkPatternDto, AppError> {
    let row: WorkPatternRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "INSERT INTO work_patterns (name, grace_minutes, is_default) \
         VALUES ($1, $2, $3) RETURNING {PATTERN_COLUMNS}"
    )))
    .bind(name)
    .bind(grace_minutes)
    .bind(is_default)
    .fetch_one(pool)
    .await
    .map_err(map_pattern_write_error)?;
    Ok(WorkPatternDto::from(row))
}

async fn ensure_no_other_default(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    exclude_id: Uuid,
) -> Result<(), AppError> {
    let other_default: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM work_patterns WHERE is_default = true AND deleted_at IS NULL AND id <> $1)",
    )
    .bind(exclude_id)
    .fetch_one(&mut **tx)
    .await?;
    if other_default {
        return Err(AppError::conflict(
            "DEFAULT_PATTERN_EXISTS",
            "Sudah ada pola kerja default aktif; nonaktifkan pola default sebelumnya terlebih dahulu",
        ));
    }
    Ok(())
}

pub(in crate::modules::work_patterns) async fn update_pattern(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    grace_minutes: Option<i32>,
    is_default: Option<bool>,
) -> Result<WorkPatternDto, AppError> {
    let mut tx = pool.begin().await?;
    let _ = lock_active_pattern(&mut tx, id).await?;
    if is_default == Some(true) {
        ensure_no_other_default(&mut tx, id).await?;
    }
    let row: WorkPatternRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE work_patterns \
         SET name = COALESCE($2, name), grace_minutes = COALESCE($3, grace_minutes), \
             is_default = COALESCE($4, is_default), updated_at = now() \
         WHERE id = $1 RETURNING {PATTERN_COLUMNS}"
    )))
    .bind(id)
    .bind(name)
    .bind(grace_minutes)
    .bind(is_default)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_pattern_write_error)?;
    tx.commit().await?;
    Ok(WorkPatternDto::from(row))
}

pub(in crate::modules::work_patterns) async fn soft_delete_pattern(
    pool: &PgPool,
    id: Uuid,
) -> Result<WorkPatternDto, AppError> {
    let mut tx = pool.begin().await?;
    if lock_active_pattern(&mut tx, id).await? {
        return Err(AppError::conflict(
            "CANNOT_DELETE_DEFAULT_PATTERN",
            "Pola kerja default tidak dapat dihapus",
        ));
    }
    let assigned_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM work_pattern_assignments WHERE work_pattern_id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if assigned_count > 0 {
        return Err(AppError::conflict(
            "WORK_PATTERN_IN_USE",
            "Pola kerja masih digunakan oleh penugasan aktif",
        ));
    }
    let row: WorkPatternRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE work_patterns SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 RETURNING {PATTERN_COLUMNS}"
    )))
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(WorkPatternDto::from(row))
}

pub(in crate::modules::work_patterns) async fn replace_days(
    pool: &PgPool,
    id: Uuid,
    days: &[ValidatedDayInput],
) -> Result<Vec<WorkPatternDayDto>, AppError> {
    let mut tx = pool.begin().await?;
    let _ = lock_active_pattern(&mut tx, id).await?;
    sqlx::query("DELETE FROM work_pattern_days WHERE work_pattern_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let weekdays: Vec<i32> = days.iter().map(|d| d.weekday).collect();
    let working: Vec<bool> = days.iter().map(|d| d.is_working_day).collect();
    let starts: Vec<&str> = days.iter().map(|d| d.start_time.as_str()).collect();
    let ends: Vec<&str> = days.iter().map(|d| d.end_time.as_str()).collect();
    let insert_sql = format!(
        "INSERT INTO work_pattern_days (work_pattern_id, weekday, is_working_day, start_time, end_time) \
         SELECT $1, * FROM UNNEST($2::int4[], $3::bool[], $4::text[], $5::text[]) \
         RETURNING {DAY_COLUMNS}"
    );
    let mut inserted: Vec<WorkPatternDayRow> = sqlx::query_as(sqlx::AssertSqlSafe(insert_sql))
        .bind(id)
        .bind(&weekdays)
        .bind(&working)
        .bind(&starts)
        .bind(&ends)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    inserted.sort_by_key(|row| row.weekday);
    Ok(inserted.into_iter().map(WorkPatternDayDto::from).collect())
}
