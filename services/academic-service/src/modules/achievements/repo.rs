pub(crate) mod bulk;

use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{AchievementDto, ValidatedAchievement};

const SELECT_ACHIEVEMENTS: &str = "\
SELECT a.id, a.enrollment_id, a.semester_id, a.name,
       a.field_id, f.name AS field_name,
       a.level_id, l.name AS level_name,
       a.rank, a.achieved_on, a.is_public
FROM student_achievements a
LEFT JOIN competition_fields f ON f.id = a.field_id
LEFT JOIN competition_levels l ON l.id = a.level_id";

const ORDER_BY: &str = "ORDER BY a.achieved_on DESC NULLS LAST, a.name ASC, a.id ASC";

#[derive(FromRow)]
struct AchievementRow {
    id: Uuid,
    enrollment_id: Uuid,
    semester_id: Uuid,
    name: String,
    field_id: Option<Uuid>,
    field_name: Option<String>,
    level_id: Option<Uuid>,
    level_name: Option<String>,
    rank: Option<String>,
    achieved_on: Option<jiff_sqlx::Date>,
    is_public: bool,
}

impl From<AchievementRow> for AchievementDto {
    fn from(row: AchievementRow) -> Self {
        Self {
            id: row.id,
            enrollment_id: row.enrollment_id,
            semester_id: row.semester_id,
            name: row.name,
            field_id: row.field_id,
            field_name: row.field_name,
            level_id: row.level_id,
            level_name: row.level_name,
            rank: row.rank,
            achieved_on: row.achieved_on.map(jiff_sqlx::Date::to_jiff),
            is_public: row.is_public,
        }
    }
}

pub(crate) async fn list_by_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<AchievementDto>, AppError> {
    let sql = format!(
        "{SELECT_ACHIEVEMENTS}
         WHERE a.semester_id = $1 AND a.deleted_at IS NULL
         {ORDER_BY}"
    );
    let rows: Vec<AchievementRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(AchievementDto::from).collect())
}

pub(crate) async fn list_by_enrollments(
    pool: &PgPool,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<Vec<AchievementDto>, AppError> {
    let sql = format!(
        "{SELECT_ACHIEVEMENTS}
         WHERE a.semester_id = $1
           AND a.deleted_at IS NULL
           AND a.enrollment_id = ANY($2)
         {ORDER_BY}"
    );
    let rows: Vec<AchievementRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(semester_id)
        .bind(enrollment_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(AchievementDto::from).collect())
}

async fn assert_references_active_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    field_id: Option<Uuid>,
    level_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(fid) = field_id {
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM competition_fields
                 WHERE id = $1 AND is_active = true AND deleted_at IS NULL
             )",
        )
        .bind(fid)
        .fetch_one(&mut **tx)
        .await?;
        if !ok {
            return Err(AppError::bad_request("COMPETITION_FIELD_NOT_FOUND"));
        }
    }
    if let Some(lid) = level_id {
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM competition_levels
                 WHERE id = $1 AND is_active = true AND deleted_at IS NULL
             )",
        )
        .bind(lid)
        .fetch_one(&mut **tx)
        .await?;
        if !ok {
            return Err(AppError::bad_request("COMPETITION_LEVEL_NOT_FOUND"));
        }
    }
    Ok(())
}

pub(crate) async fn create_tx(pool: &PgPool, input: &ValidatedAchievement) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    assert_references_active_in_tx(&mut tx, input.field_id, input.level_id).await?;
    sqlx::query(
        "INSERT INTO student_achievements
             (enrollment_id, semester_id, name, field_id, level_id, rank, achieved_on, is_public)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(input.enrollment_id)
    .bind(input.semester_id)
    .bind(&input.name)
    .bind(input.field_id)
    .bind(input.level_id)
    .bind(&input.rank)
    .bind(input.achieved_on.map(ToSqlx::to_sqlx))
    .bind(input.is_public.unwrap_or_default())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn update_tx(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedAchievement,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM student_achievements WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("ACHIEVEMENT_NOT_FOUND"));
    }

    assert_references_active_in_tx(&mut tx, input.field_id, input.level_id).await?;
    sqlx::query(
        "UPDATE student_achievements
         SET enrollment_id = $2,
             semester_id = $3,
             name = $4,
             field_id = $5,
             level_id = $6,
             rank = $7,
             achieved_on = $8,
             is_public = COALESCE($9, is_public),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(input.enrollment_id)
    .bind(input.semester_id)
    .bind(&input.name)
    .bind(input.field_id)
    .bind(input.level_id)
    .bind(&input.rank)
    .bind(input.achieved_on.map(ToSqlx::to_sqlx))
    .bind(input.is_public)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE student_achievements
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("ACHIEVEMENT_NOT_FOUND"));
    }
    Ok(())
}
