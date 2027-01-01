use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::batch_ta_repo::{resolve_semester_tx, resolve_ta_tx, validate_classroom_and_slots_tx};
use super::conflicts::{find_slot_conflict_tx, lock_schedule_teacher_changes_tx};
use super::place_repo::place_schedule_tx;
use crate::modules::schedules::domain::schedule_dto::ScheduleConflictInfo;
use crate::modules::schedules::domain::schedule_inputs::{
    BatchScheduleLessonInput, ValidatedBatchUpsertSchedule,
};
use crate::shared::day::Day;

pub(crate) enum BatchOutcome {
    Committed(i64),
    ClassroomConflict(ScheduleConflictInfo),
    TeacherConflict(ScheduleConflictInfo),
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
    let ta = resolve_ta_tx(
        tx,
        classroom_id,
        lesson.subject_id,
        semester_id,
        lesson.teaching_assignment_id,
    )
    .await?;
    if let Some(clash) = find_slot_conflict_tx(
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
    if let Some(clash) = find_slot_conflict_tx(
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
    place_schedule_tx(tx, ta.id, lesson.time_slot_id, day.as_str(), None).await?;
    Ok(None)
}

pub(crate) async fn upsert_day_tx(
    pool: &PgPool,
    classroom_id: Uuid,
    input: &ValidatedBatchUpsertSchedule,
    today: jiff::civil::Date,
) -> Result<BatchOutcome, AppError> {
    let mut tx = pool.begin().await?;
    lock_schedule_teacher_changes_tx(&mut tx, false).await?;
    let sem = resolve_semester_tx(&mut tx, input.semester_id, today).await?;
    let lock_key = format!("schedule-batch:{}:{}", sem.id, input.day.as_str());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await?;
    let slot_ids: Vec<Uuid> = input.lessons.iter().map(|l| l.time_slot_id).collect();
    validate_classroom_and_slots_tx(
        &mut tx,
        classroom_id,
        &sem,
        input.semester_id.is_some(),
        &slot_ids,
    )
    .await?;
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
