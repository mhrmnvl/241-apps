use std::collections::HashSet;

use service_kit::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::queries;
use crate::modules::classrooms::domain::{
    ClassroomDto, CopyClassroomsResultDto, ValidatedCreateClassroom, ValidatedUpdateClassroom,
};

#[derive(FromRow)]
struct SourceClassroomRow {
    grade_id: Uuid,
    code: String,
    name: Option<String>,
    capacity: i32,
    is_active: bool,
}

#[derive(FromRow)]
struct TargetKeyRow {
    grade_id: Uuid,
    code: String,
}

pub(crate) async fn insert(
    pool: &PgPool,
    input: &ValidatedCreateClassroom,
) -> Result<ClassroomDto, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(input.academic_year_id)
    .bind(input.grade_id)
    .bind(&input.code)
    .bind(&input.name)
    .bind(input.capacity)
    .bind(input.is_active)
    .fetch_one(pool)
    .await?;
    queries::find_by_id(pool, id).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateClassroom,
) -> Result<ClassroomDto, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE classrooms
         SET academic_year_id = COALESCE($2, academic_year_id),
             grade_id = COALESCE($3, grade_id),
             code = COALESCE($4, code),
             name = CASE WHEN $5 THEN $6 ELSE name END,
             capacity = COALESCE($7, capacity),
             is_active = COALESCE($8, is_active)
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(input.academic_year_id)
    .bind(input.grade_id)
    .bind(&input.code)
    .bind(input.name.is_changed())
    .bind(input.name.value().map(String::as_str))
    .bind(input.capacity)
    .bind(input.is_active)
    .fetch_optional(pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("CLASSROOM_NOT_FOUND"))?;
    queries::find_by_id(pool, updated_id).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM classrooms WHERE id=$1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("CLASSROOM_NOT_FOUND"))?;
    let dependent: Option<String> = sqlx::query_scalar(
        "SELECT CASE
            WHEN EXISTS (SELECT 1 FROM teaching_assignments WHERE classroom_id=$1 AND deleted_at IS NULL) THEN 'TEACHING_ASSIGNMENTS'
            WHEN EXISTS (SELECT 1 FROM classroom_supervisors WHERE classroom_id=$1 AND deleted_at IS NULL) THEN 'HOMEROOM_TEACHERS'
            WHEN EXISTS (SELECT 1 FROM classroom_structures WHERE classroom_id=$1 AND deleted_at IS NULL) THEN 'CLASSROOM_STRUCTURES'
            WHEN EXISTS (SELECT 1 FROM academic_calendar_classrooms link JOIN academic_calendars cal ON cal.id=link.academic_calendar_id WHERE link.classroom_id=$1 AND cal.deleted_at IS NULL) THEN 'CALENDAR_ENTRIES'
         END",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(reason) = dependent {
        return Err(AppError::conflict("CLASSROOM_NOT_DELETABLE").with("dependent", &reason));
    }
    sqlx::query("UPDATE classrooms SET deleted_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

async fn insert_missing_classrooms(
    tx: &mut Transaction<'_, Postgres>,
    target_academic_year_id: Uuid,
    source: Vec<SourceClassroomRow>,
    taken: &HashSet<(Uuid, String)>,
) -> Result<i64, AppError> {
    let mut created: i64 = 0;
    for row in source {
        if taken.contains(&(row.grade_id, row.code.clone())) {
            continue;
        }
        let res = sqlx::query(
            "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (academic_year_id, code) WHERE deleted_at IS NULL DO NOTHING",
        )
        .bind(target_academic_year_id)
        .bind(row.grade_id)
        .bind(&row.code)
        .bind(&row.name)
        .bind(row.capacity)
        .bind(row.is_active)
        .execute(&mut **tx)
        .await?;
        created += i64::try_from(res.rows_affected()).unwrap_or(0);
    }
    Ok(created)
}

pub(crate) async fn copy_to_academic_year_tx(
    pool: &PgPool,
    source_academic_year_id: Uuid,
    target_academic_year_id: Uuid,
) -> Result<CopyClassroomsResultDto, AppError> {
    let mut tx = pool.begin().await?;
    let source: Vec<SourceClassroomRow> = sqlx::query_as(
        "SELECT grade_id, code, name, capacity, is_active
         FROM classrooms
         WHERE academic_year_id = $1 AND deleted_at IS NULL
         ORDER BY grade_id ASC, code ASC, id ASC",
    )
    .bind(source_academic_year_id)
    .fetch_all(&mut *tx)
    .await?;

    if source.is_empty() {
        tx.rollback().await?;
        return Ok(CopyClassroomsResultDto {
            created: 0,
            skipped: 0,
        });
    }

    let existing: Vec<TargetKeyRow> = sqlx::query_as(
        "SELECT grade_id, code
         FROM classrooms
         WHERE academic_year_id = $1 AND deleted_at IS NULL",
    )
    .bind(target_academic_year_id)
    .fetch_all(&mut *tx)
    .await?;
    let taken: HashSet<(Uuid, String)> = existing
        .into_iter()
        .map(|row| (row.grade_id, row.code))
        .collect();

    let total_source = i64::try_from(source.len()).unwrap_or(i64::MAX);
    let created =
        insert_missing_classrooms(&mut tx, target_academic_year_id, source, &taken).await?;
    tx.commit().await?;
    Ok(CopyClassroomsResultDto {
        created,
        skipped: total_source - created,
    })
}
