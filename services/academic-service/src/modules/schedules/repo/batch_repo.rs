use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::batch_ta_repo::{
    resolve_active_semester_tx, resolve_or_create_ta_tx, validate_classroom_and_slots_tx,
};
use super::{CONFLICT_SELECT, LIVE_SCHEDULE_PREDICATE, ScheduleConflictRow};
use crate::modules::schedules::domain::schedule_dtos::ScheduleConflictInfo;
use crate::modules::schedules::domain::schedule_inputs::{
    BatchScheduleLessonInput, ValidatedBatchUpsertSchedule,
};
use crate::shared::day::Day;

pub(crate) enum BatchOutcome {
    Committed(i64),
    ClassroomConflict(ScheduleConflictInfo),
    TeacherConflict(ScheduleConflictInfo),
}

async fn find_conflict_tx(
    tx: &mut Transaction<'_, Postgres>,
    column: &'static str,
    entity_id: Uuid,
    semester_id: Uuid,
    time_slot_id: Uuid,
    day: Day,
) -> Result<Option<ScheduleConflictInfo>, AppError> {
    let sql = format!(
        "{CONFLICT_SELECT}
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND ta.{column} = $1 AND ta.semester_id = $2
           AND sch.time_slot_id = $3 AND sch.day = $4
         LIMIT 1"
    );
    let row: Option<ScheduleConflictRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(entity_id)
        .bind(semester_id)
        .bind(time_slot_id)
        .bind(day.as_str())
        .fetch_optional(&mut **tx)
        .await?;
    row.map(ScheduleConflictRow::into_info).transpose()
}

async fn restore_or_insert_schedule_tx(
    tx: &mut Transaction<'_, Postgres>,
    ta_id: Uuid,
    time_slot_id: Uuid,
    day: Day,
) -> Result<(), AppError> {
    let soft_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM schedules
         WHERE teaching_assignment_id = $1 AND day = $2 AND time_slot_id = $3
           AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1",
    )
    .bind(ta_id)
    .bind(day.as_str())
    .bind(time_slot_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(existing_id) = soft_id {
        sqlx::query("UPDATE schedules SET deleted_at = NULL WHERE id = $1")
            .bind(existing_id)
            .execute(&mut **tx)
            .await?;
    } else {
        sqlx::query(
            "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day)
             VALUES ($1, $2, $3)",
        )
        .bind(ta_id)
        .bind(time_slot_id)
        .bind(day.as_str())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn soft_delete_classroom_day_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester_id: Uuid,
    day: Day,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE schedules sch
         SET deleted_at = now()
         FROM teaching_assignments ta
         WHERE sch.teaching_assignment_id = ta.id
           AND ta.classroom_id = $1 AND ta.semester_id = $2
           AND sch.day = $3 AND sch.deleted_at IS NULL",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(day.as_str())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn apply_lesson_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester_id: Uuid,
    day: Day,
    lesson: BatchScheduleLessonInput,
) -> Result<Option<BatchOutcome>, AppError> {
    let ta = resolve_or_create_ta_tx(tx, classroom_id, lesson.subject_id, semester_id).await?;
    if let Some(clash) = find_conflict_tx(
        tx,
        "classroom_id",
        classroom_id,
        semester_id,
        lesson.time_slot_id,
        day,
    )
    .await?
    {
        return Ok(Some(BatchOutcome::ClassroomConflict(clash)));
    }
    if let Some(clash) = find_conflict_tx(
        tx,
        "employee_id",
        ta.employee_id,
        semester_id,
        lesson.time_slot_id,
        day,
    )
    .await?
    {
        return Ok(Some(BatchOutcome::TeacherConflict(clash)));
    }
    restore_or_insert_schedule_tx(tx, ta.id, lesson.time_slot_id, day).await?;
    Ok(None)
}

pub(crate) async fn upsert_day_tx(
    pool: &PgPool,
    classroom_id: Uuid,
    input: &ValidatedBatchUpsertSchedule,
) -> Result<BatchOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let sem = resolve_active_semester_tx(&mut tx).await?;
    let lock_key = format!("schedule-batch:{}:{}", sem.id, input.day.as_str());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await?;
    let slot_ids: Vec<Uuid> = input.lessons.iter().map(|l| l.time_slot_id).collect();
    validate_classroom_and_slots_tx(&mut tx, classroom_id, sem.academic_year_id, &slot_ids).await?;
    soft_delete_classroom_day_tx(&mut tx, classroom_id, sem.id, input.day).await?;

    let mut created: i64 = 0;
    for &lesson in &input.lessons {
        if let Some(conflict) =
            apply_lesson_tx(&mut tx, classroom_id, sem.id, input.day, lesson).await?
        {
            tx.rollback().await?;
            return Ok(conflict);
        }
        created += 1;
    }

    tx.commit().await?;
    Ok(BatchOutcome::Committed(created))
}
