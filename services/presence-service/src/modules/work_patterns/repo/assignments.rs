use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::PatternAssignmentWindow;
use super::super::http::dto::{WorkPatternAssignmentDto, WorkPatternAssignmentHolderDto};

#[derive(FromRow)]
pub(in crate::modules::work_patterns) struct WorkPatternAssignmentRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub work_pattern_id: Uuid,
    pub effective_from: jiff_sqlx::Date,
    pub effective_to: Option<jiff_sqlx::Date>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub pattern_name: String,
}

impl WorkPatternAssignmentRow {
    pub(in crate::modules::work_patterns) fn into_dto(
        self,
        holder: WorkPatternAssignmentHolderDto,
    ) -> WorkPatternAssignmentDto {
        WorkPatternAssignmentDto {
            id: self.id,
            user_id: self.user_id,
            work_pattern_id: self.work_pattern_id,
            effective_from: self.effective_from.to_jiff(),
            effective_to: self.effective_to.map(jiff_sqlx::Date::to_jiff),
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            pattern_name: self.pattern_name,
            holder,
        }
    }
}

#[derive(FromRow)]
struct InsertedAssignmentRow {
    id: Uuid,
    user_id: Uuid,
    work_pattern_id: Uuid,
    effective_from: jiff_sqlx::Date,
    effective_to: Option<jiff_sqlx::Date>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct WindowRow {
    work_pattern_id: Uuid,
    effective_from: jiff_sqlx::Date,
    effective_to: Option<jiff_sqlx::Date>,
}

pub(in crate::modules::work_patterns) async fn list_assignments(
    pool: &PgPool,
    user_id: Option<Uuid>,
) -> Result<Vec<WorkPatternAssignmentRow>, AppError> {
    let rows: Vec<WorkPatternAssignmentRow> = sqlx::query_as(
        "SELECT wpa.id, wpa.user_id, wpa.work_pattern_id, wpa.effective_from, wpa.effective_to, \
                wpa.created_at, wpa.updated_at, wp.name AS pattern_name \
         FROM work_pattern_assignments wpa \
         INNER JOIN work_patterns wp ON wp.id = wpa.work_pattern_id \
         WHERE wpa.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR wpa.user_id = $1) \
         ORDER BY wpa.effective_from DESC, wpa.id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(in crate::modules::work_patterns) async fn assign_pattern(
    pool: &PgPool,
    user_id: Uuid,
    work_pattern_id: Uuid,
    effective_from: Date,
) -> Result<WorkPatternAssignmentRow, AppError> {
    let day_before = effective_from.yesterday().map_err(|_| {
        AppError::bad_request_code("INVALID_DATE", "Tanggal effectiveFrom tidak valid")
    })?;
    let mut tx = pool.begin().await?;
    let pattern_name: Option<String> = sqlx::query_scalar(
        "SELECT name FROM work_patterns WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(work_pattern_id)
    .fetch_optional(&mut *tx)
    .await?;
    let pattern_name =
        pattern_name.ok_or_else(|| AppError::not_found("Pola kerja tidak ditemukan"))?;

    sqlx::query(
        "UPDATE work_pattern_assignments \
         SET effective_to = $2, updated_at = now() \
         WHERE user_id = $1 AND deleted_at IS NULL AND effective_to IS NULL AND effective_from < $3",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(day_before))
    .bind(jiff_sqlx::Date::from(effective_from))
    .execute(&mut *tx)
    .await?;

    let inserted: InsertedAssignmentRow = sqlx::query_as(
        "INSERT INTO work_pattern_assignments (user_id, work_pattern_id, effective_from) \
         VALUES ($1, $2, $3) \
         RETURNING id, user_id, work_pattern_id, effective_from, effective_to, created_at, updated_at",
    )
    .bind(user_id)
    .bind(work_pattern_id)
    .bind(jiff_sqlx::Date::from(effective_from))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(WorkPatternAssignmentRow {
        id: inserted.id,
        user_id: inserted.user_id,
        work_pattern_id: inserted.work_pattern_id,
        effective_from: inserted.effective_from,
        effective_to: inserted.effective_to,
        created_at: inserted.created_at,
        updated_at: inserted.updated_at,
        pattern_name,
    })
}

pub(in crate::modules::work_patterns) async fn list_overlapping_windows(
    pool: &PgPool,
    user_id: Uuid,
    start: Date,
    end: Date,
) -> Result<Vec<PatternAssignmentWindow>, AppError> {
    let rows: Vec<WindowRow> = sqlx::query_as(
        "SELECT work_pattern_id, effective_from, effective_to \
         FROM work_pattern_assignments \
         WHERE user_id = $1 AND deleted_at IS NULL \
           AND effective_from <= $3 AND (effective_to IS NULL OR effective_to >= $2) \
         ORDER BY effective_from DESC, id ASC",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| PatternAssignmentWindow {
            work_pattern_id: row.work_pattern_id,
            effective_from: row.effective_from.to_jiff(),
            effective_to: row.effective_to.map(jiff_sqlx::Date::to_jiff),
        })
        .collect())
}
