use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{TeachingAssignmentRow, queries, scope};
use crate::modules::schedules::{
    ScheduleConflictInfo, find_replacement_conflict_tx, lock_schedule_teacher_changes_tx,
};
use crate::modules::teaching_assignments::domain::{
    SKIP_ALREADY_ASSIGNED, SkippedClassroomDto, ValidatedCreateTeachingAssignment,
    ValidatedUpdateTeachingAssignment,
};

pub(crate) struct MultiCreateOutcome {
    pub created_ids: Vec<Uuid>,
    pub skipped: Vec<SkippedClassroomDto>,
}

async fn upsert_single_classroom(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let latest: Option<(Uuid, bool, bool)> = sqlx::query_as(
        "SELECT id, deleted_at IS NULL, removed_empty_at IS NOT NULL
         FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4
         ORDER BY deleted_at DESC NULLS FIRST, id ASC LIMIT 1 FOR UPDATE",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some((id, active, removed_empty)) = latest {
        if active {
            return Ok(None);
        }
        if !removed_empty {
            sqlx::query(
                "UPDATE teaching_assignments SET deleted_at = NULL, passing_score = NULL WHERE id = $1",
            )
            .bind(id)
            .execute(&mut **tx)
            .await?;
            return Ok(Some(id));
        }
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
    today: jiff::civil::Date,
) -> Result<Result<TeachingAssignmentRow, ScheduleConflictInfo>, AppError> {
    let mut tx = pool.begin().await?;
    if input.employee_id.is_some() {
        lock_schedule_teacher_changes_tx(&mut tx, true).await?;
    }
    scope::check_change(&mut tx, id, today, Some(input)).await?;
    if let Some(employee_id) = input.employee_id
        && let Some(conflict) = find_replacement_conflict_tx(&mut tx, id, employee_id).await?
    {
        tx.rollback().await?;
        return Ok(Err(conflict));
    }
    sqlx::query(
        "UPDATE teaching_assignments
         SET employee_id = COALESCE($2, employee_id),
             classroom_id = COALESCE($3, classroom_id),
             subject_id = COALESCE($4, subject_id),
             semester_id = COALESCE($5, semester_id),
             passing_score = CASE WHEN $6 THEN $7 ELSE passing_score END
         WHERE id = $1",
    )
    .bind(id)
    .bind(input.employee_id)
    .bind(input.classroom_id)
    .bind(input.subject_id)
    .bind(input.semester_id)
    .bind(input.passing_score.is_changed())
    .bind(input.passing_score.value().copied())
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        if service_kit::sql::is_unique_violation(&error) {
            AppError::conflict("DUPLICATE_TEACHING_ASSIGNMENT")
        } else {
            AppError::from(error)
        }
    })?;
    let row = queries::find_by_id(&mut *tx, id, today)
        .await?
        .ok_or_else(|| AppError::not_found("TEACHING_ASSIGNMENT_NOT_FOUND"))?;
    tx.commit().await?;
    Ok(Ok(row))
}

pub(crate) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
    today: jiff::civil::Date,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    scope::check_change(&mut tx, id, today, None).await?;
    sqlx::query("UPDATE teaching_assignments SET deleted_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
