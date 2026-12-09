use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::semester_rollovers::domain::RolloverCountsDto;

#[derive(FromRow)]
struct SourceAssignmentRow {
    id: Uuid,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
}

#[derive(FromRow)]
struct SourceScheduleRow {
    teaching_assignment_id: Uuid,
    time_slot_id: Uuid,
    day: String,
    room: Option<String>,
}

async fn fetch_schedules_by_ta_tx(
    tx: &mut Transaction<'_, Postgres>,
    ta_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<SourceScheduleRow>>, AppError> {
    if ta_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<SourceScheduleRow> = sqlx::query_as(
        "SELECT sch.teaching_assignment_id, sch.time_slot_id, sch.day, sch.room
         FROM schedules sch
         INNER JOIN time_slots ts ON ts.id = sch.time_slot_id
         WHERE sch.teaching_assignment_id = ANY($1)
           AND sch.deleted_at IS NULL AND ts.deleted_at IS NULL
         ORDER BY sch.id ASC",
    )
    .bind(ta_ids)
    .fetch_all(&mut **tx)
    .await?;
    let mut by_ta: HashMap<Uuid, Vec<SourceScheduleRow>> = HashMap::new();
    for row in rows {
        by_ta
            .entry(row.teaching_assignment_id)
            .or_default()
            .push(row);
    }
    Ok(by_ta)
}

async fn resolve_or_insert_ta_tx(
    tx: &mut Transaction<'_, Postgres>,
    row: &SourceAssignmentRow,
    new_classroom_id: Uuid,
    target_semester_id: Uuid,
    counts: &mut RolloverCountsDto,
) -> Result<Uuid, AppError> {
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO teaching_assignments
            (employee_id, classroom_id, subject_id, semester_id, passing_score)
         VALUES ($1, $2, $3, $4, NULL)
         ON CONFLICT (employee_id, classroom_id, subject_id, semester_id)
            WHERE deleted_at IS NULL DO NOTHING
         RETURNING id",
    )
    .bind(row.employee_id)
    .bind(new_classroom_id)
    .bind(row.subject_id)
    .bind(target_semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(created_id) = inserted {
        counts.created += 1;
        return Ok(created_id);
    }
    counts.skipped += 1;
    let existing_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4 AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(row.employee_id)
    .bind(new_classroom_id)
    .bind(row.subject_id)
    .bind(target_semester_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(existing_id)
}

async fn copy_schedules_for_ta_tx(
    tx: &mut Transaction<'_, Postgres>,
    target_ta_id: Uuid,
    schedules: &[SourceScheduleRow],
    counts: &mut RolloverCountsDto,
) -> Result<(), AppError> {
    for sch in schedules {
        let res = sqlx::query(
            "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (teaching_assignment_id, day, time_slot_id)
                WHERE deleted_at IS NULL DO NOTHING",
        )
        .bind(target_ta_id)
        .bind(sch.time_slot_id)
        .bind(&sch.day)
        .bind(&sch.room)
        .execute(&mut **tx)
        .await?;
        counts.record(res.rows_affected() > 0);
    }
    Ok(())
}

pub(super) async fn copy_assignments_and_schedules_tx(
    tx: &mut Transaction<'_, Postgres>,
    source_semester_id: Uuid,
    target_semester_id: Uuid,
    classroom_map: &HashMap<Uuid, Uuid>,
) -> Result<(RolloverCountsDto, RolloverCountsDto), AppError> {
    let rows: Vec<SourceAssignmentRow> = sqlx::query_as(
        "SELECT ta.id, ta.employee_id, ta.classroom_id, ta.subject_id
         FROM teaching_assignments ta
         INNER JOIN classrooms c ON c.id = ta.classroom_id
         INNER JOIN subjects subj ON subj.id = ta.subject_id
         WHERE ta.semester_id = $1 AND ta.deleted_at IS NULL
           AND c.deleted_at IS NULL AND subj.deleted_at IS NULL
         ORDER BY ta.id ASC",
    )
    .bind(source_semester_id)
    .fetch_all(&mut **tx)
    .await?;
    let ta_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let schedules_by_ta = fetch_schedules_by_ta_tx(tx, &ta_ids).await?;
    let (mut ta_counts, mut sch_counts) =
        (RolloverCountsDto::default(), RolloverCountsDto::default());
    for row in rows {
        let Some(&new_classroom_id) = classroom_map.get(&row.classroom_id) else {
            continue;
        };
        let target_ta_id = resolve_or_insert_ta_tx(
            tx,
            &row,
            new_classroom_id,
            target_semester_id,
            &mut ta_counts,
        )
        .await?;
        if let Some(scheds) = schedules_by_ta.get(&row.id) {
            copy_schedules_for_ta_tx(tx, target_ta_id, scheds, &mut sch_counts).await?;
        }
    }
    Ok((ta_counts, sch_counts))
}
