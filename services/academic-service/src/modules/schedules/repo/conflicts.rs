use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::{CONFLICT_SELECT, DAY_ORDER_SQL, LIVE_SCHEDULE_PREDICATE, ScheduleConflictRow};
use crate::modules::schedules::domain::schedule_dto::ScheduleConflictInfo;
use crate::shared::day::Day;

fn conflict_sql(predicate: &str) -> String {
    format!(
        "{CONFLICT_SELECT} WHERE {LIVE_SCHEDULE_PREDICATE} AND {predicate}
         ORDER BY {DAY_ORDER_SQL} LIMIT 1"
    )
}

pub(super) async fn find_slot_conflict_tx(
    tx: &mut Transaction<'_, Postgres>,
    column: &'static str,
    entity_id: Uuid,
    semester_id: Uuid,
    time_slot_id: Uuid,
    day: Day,
) -> Result<Option<ScheduleConflictInfo>, AppError> {
    let sql = conflict_sql(&format!(
        "ta.{column} = $1 AND ta.semester_id = $2 AND sch.time_slot_id = $3 AND sch.day = $4"
    ));
    let row: Option<ScheduleConflictRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(entity_id)
        .bind(semester_id)
        .bind(time_slot_id)
        .bind(day.as_str())
        .fetch_optional(&mut **tx)
        .await?;
    row.map(ScheduleConflictRow::into_info).transpose()
}

pub(crate) async fn find_replacement_conflict_tx(
    tx: &mut Transaction<'_, Postgres>,
    assignment_id: Uuid,
    replacement_id: Uuid,
) -> Result<Option<ScheduleConflictInfo>, AppError> {
    let sql = conflict_sql(
        "ta.employee_id = $1 AND ta.id <> $2 AND EXISTS (
             SELECT 1 FROM teaching_assignments current_assignment
             JOIN schedules current_schedule ON current_schedule.teaching_assignment_id = current_assignment.id
             WHERE current_assignment.id = $2 AND current_assignment.semester_id = ta.semester_id
               AND current_assignment.employee_id <> $1 AND current_schedule.deleted_at IS NULL
               AND current_schedule.day = sch.day AND current_schedule.time_slot_id = sch.time_slot_id
         )",
    );
    let row: Option<ScheduleConflictRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(replacement_id)
        .bind(assignment_id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(ScheduleConflictRow::into_info).transpose()
}

pub(crate) async fn lock_schedule_teacher_changes_tx(
    tx: &mut Transaction<'_, Postgres>,
    replaces_teacher: bool,
) -> Result<(), AppError> {
    let sql = if replaces_teacher {
        "SELECT pg_advisory_xact_lock(hashtext('schedule-teacher-changes'))"
    } else {
        "SELECT pg_advisory_xact_lock_shared(hashtext('schedule-teacher-changes'))"
    };
    sqlx::query(sql).execute(&mut **tx).await?;
    Ok(())
}
