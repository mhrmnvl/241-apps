use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{TeachingAssignmentRow, queries};
use crate::modules::teaching_assignments::domain::{
    SKIP_ALREADY_ASSIGNED, SkippedClassroomDto, ValidatedCreateTeachingAssignment,
    ValidatedUpdateTeachingAssignment,
};

pub(crate) struct MultiCreateOutcome {
    pub created_ids: Vec<Uuid>,
    pub skipped: Vec<SkippedClassroomDto>,
}

async fn find_matching_id(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    deleted: bool,
) -> Result<Option<Uuid>, AppError> {
    let sql = if deleted {
        "SELECT id FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4
           AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1"
    } else {
        "SELECT id FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4
           AND deleted_at IS NULL LIMIT 1"
    };
    let id: Option<Uuid> = sqlx::query_scalar(sql)
        .bind(employee_id)
        .bind(classroom_id)
        .bind(subject_id)
        .bind(semester_id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(id)
}

async fn upsert_single_classroom(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    if find_matching_id(
        tx,
        employee_id,
        classroom_id,
        subject_id,
        semester_id,
        false,
    )
    .await?
    .is_some()
    {
        return Ok(None);
    }
    if let Some(soft_id) =
        find_matching_id(tx, employee_id, classroom_id, subject_id, semester_id, true).await?
    {
        sqlx::query(
            "UPDATE teaching_assignments SET deleted_at = NULL, passing_score = NULL WHERE id = $1",
        )
        .bind(soft_id)
        .execute(&mut **tx)
        .await?;
        return Ok(Some(soft_id));
    }
    let new_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(Some(new_id))
}

pub(crate) async fn create_batch_tx(
    pool: &PgPool,
    input: &ValidatedCreateTeachingAssignment,
) -> Result<MultiCreateOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let mut created_ids = Vec::with_capacity(input.classroom_ids.len());
    let mut skipped = Vec::new();
    for &classroom_id in &input.classroom_ids {
        if let Some(id) = upsert_single_classroom(
            &mut tx,
            input.employee_id,
            classroom_id,
            input.subject_id,
            input.semester_id,
        )
        .await?
        {
            created_ids.push(id);
        } else {
            skipped.push(SkippedClassroomDto {
                classroom_id,
                reason: SKIP_ALREADY_ASSIGNED.to_owned(),
            });
        }
    }
    if created_ids.is_empty() {
        tx.rollback().await?;
        return Err(AppError::conflict("ALL_TEACHING_ASSIGNMENTS_EXIST"));
    }
    tx.commit().await?;
    Ok(MultiCreateOutcome {
        created_ids,
        skipped,
    })
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateTeachingAssignment,
) -> Result<TeachingAssignmentRow, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE teaching_assignments
         SET employee_id = COALESCE($2, employee_id),
             classroom_id = COALESCE($3, classroom_id),
             subject_id = COALESCE($4, subject_id),
             semester_id = COALESCE($5, semester_id),
             passing_score = CASE WHEN $6 THEN $7 ELSE passing_score END
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(input.employee_id)
    .bind(input.classroom_id)
    .bind(input.subject_id)
    .bind(input.semester_id)
    .bind(input.passing_score.is_changed())
    .bind(input.passing_score.value().copied())
    .fetch_optional(pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("TEACHING_ASSIGNMENT_NOT_FOUND"))?;
    queries::find_by_id(pool, updated_id)
        .await?
        .ok_or_else(|| AppError::not_found("TEACHING_ASSIGNMENT_NOT_FOUND"))
}

pub(crate) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
    today: jiff::civil::Date,
) -> Result<(), AppError> {
    use jiff_sqlx::ToSqlx;
    let mut tx = pool.begin().await?;
    let upcoming: bool = sqlx::query_scalar(
        "SELECT NOT s.is_active AND s.deleted_at IS NULL AND s.start_date IS NOT NULL AND s.start_date > $2
         FROM teaching_assignments ta JOIN semesters s ON s.id=ta.semester_id
         WHERE ta.id = $1 AND ta.deleted_at IS NULL FOR UPDATE OF ta FOR SHARE OF s",
    )
    .bind(id)
    .bind(today.to_sqlx())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("TEACHING_ASSIGNMENT_NOT_FOUND"))?;
    let dependent: Option<String> = sqlx::query_scalar(
        "SELECT CASE
            WHEN EXISTS (SELECT 1 FROM schedules WHERE teaching_assignment_id=$1 AND deleted_at IS NULL) THEN 'SCHEDULES'
            WHEN NOT $2 THEN 'POSSIBLE_SCORES'
         END",
    )
    .bind(id)
    .bind(upcoming)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(reason) = dependent {
        return Err(
            AppError::conflict("TEACHING_ASSIGNMENT_NOT_DELETABLE").with("dependent", &reason)
        );
    }
    sqlx::query("UPDATE teaching_assignments SET deleted_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
