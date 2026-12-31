use std::collections::HashMap;

use jiff::civil::Time;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::algo::{
    ClassAssignmentInput, ClassTimetableInput, TEACHING_DAYS, TimetablePeriod, TimetableRow,
    blocked_lesson_periods, build_timetable,
};
use super::runner::ClassroomRow;
use crate::shared::day::Day;

#[derive(sqlx::FromRow)]
struct PeriodRow {
    id: Uuid,
    start_time: jiff_sqlx::Time,
    end_time: jiff_sqlx::Time,
    is_lesson: bool,
    days: Vec<String>,
}

fn minutes_since_midnight(time: Time) -> u32 {
    u32::from(time.hour().unsigned_abs()) * 60 + u32::from(time.minute().unsigned_abs())
}

#[derive(sqlx::FromRow)]
struct ActiveAssignmentRow {
    id: Uuid,
    employee_id: Uuid,
    classroom_id: Uuid,
}

pub(super) struct ScheduleSyncOutcome {
    pub assignments_total: usize,
    pub schedules_created: usize,
    pub capacity: usize,
}

pub(super) async fn load_periods(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Vec<TimetablePeriod>, Box<dyn std::error::Error>> {
    let rows: Vec<PeriodRow> = sqlx::query_as(
        "SELECT ts.id, ts.start_time, ts.end_time, tst.is_lesson, tst.days::text[] AS days
         FROM time_slots ts
         JOIN time_slot_types tst ON tst.id = ts.type_id
         WHERE ts.deleted_at IS NULL AND tst.deleted_at IS NULL
         ORDER BY ts.\"order\" ASC, ts.start_time ASC, ts.id ASC",
    )
    .fetch_all(&mut **tx)
    .await?;

    let mut periods = Vec::with_capacity(rows.len());
    for row in rows {
        let days = row
            .days
            .iter()
            .map(|raw| Day::from_db(raw))
            .collect::<Result<Vec<_>, _>>()?;
        periods.push(TimetablePeriod {
            id: row.id,
            start_minutes: minutes_since_midnight(row.start_time.to_jiff()),
            end_minutes: minutes_since_midnight(row.end_time.to_jiff()),
            is_lesson: row.is_lesson,
            days,
        });
    }
    Ok(periods)
}

async fn replace_schedules(
    tx: &mut Transaction<'_, Postgres>,
    assignments: &[ActiveAssignmentRow],
    classrooms: &[ClassroomRow],
    rows: &[TimetableRow],
) -> Result<(), sqlx::Error> {
    let assignment_ids: Vec<Uuid> = assignments.iter().map(|a| a.id).collect();
    sqlx::query("DELETE FROM schedules WHERE teaching_assignment_id = ANY($1)")
        .bind(&assignment_ids)
        .execute(&mut **tx)
        .await?;

    if rows.is_empty() {
        return Ok(());
    }

    let room_of: HashMap<Uuid, &str> = classrooms.iter().map(|c| (c.id, c.code.as_str())).collect();
    let classroom_of: HashMap<Uuid, Uuid> =
        assignments.iter().map(|a| (a.id, a.classroom_id)).collect();

    let ta_ids: Vec<Uuid> = rows.iter().map(|r| r.assignment_id).collect();
    let slot_ids: Vec<Uuid> = rows.iter().map(|r| r.time_slot_id).collect();
    let days: Vec<&str> = rows.iter().map(|r| r.day.as_str()).collect();
    let rooms: Vec<String> = rows
        .iter()
        .map(|r| {
            classroom_of
                .get(&r.assignment_id)
                .and_then(|cid| room_of.get(cid))
                .map_or_else(|| "-".to_owned(), |code| (*code).to_owned())
        })
        .collect();

    sqlx::query(
        "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room)
         SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::varchar[], $4::varchar[])",
    )
    .bind(&ta_ids)
    .bind(&slot_ids)
    .bind(&days)
    .bind(&rooms)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn build_class_inputs(
    classrooms: &[ClassroomRow],
    assignments: &[ActiveAssignmentRow],
) -> Vec<ClassTimetableInput> {
    classrooms
        .iter()
        .map(|c| ClassTimetableInput {
            classroom_id: c.id,
            assignments: assignments
                .iter()
                .filter(|a| a.classroom_id == c.id)
                .map(|a| ClassAssignmentInput {
                    id: a.id,
                    employee_id: a.employee_id,
                })
                .collect(),
        })
        .collect()
}

pub(super) async fn sync_schedules(
    tx: &mut Transaction<'_, Postgres>,
    semester_id: Uuid,
    classrooms: &[ClassroomRow],
    periods: &[TimetablePeriod],
) -> Result<ScheduleSyncOutcome, sqlx::Error> {
    let classroom_ids: Vec<Uuid> = classrooms.iter().map(|c| c.id).collect();
    let assignments: Vec<ActiveAssignmentRow> = sqlx::query_as(
        "SELECT id, employee_id, classroom_id
         FROM teaching_assignments
         WHERE deleted_at IS NULL AND semester_id = $1 AND classroom_id = ANY($2)
         ORDER BY id ASC FOR SHARE",
    )
    .bind(semester_id)
    .bind(&classroom_ids)
    .fetch_all(&mut **tx)
    .await?;

    let lesson_slot_ids: Vec<Uuid> = periods
        .iter()
        .filter(|p| p.is_lesson)
        .map(|p| p.id)
        .collect();
    if lesson_slot_ids.is_empty() {
        return Ok(ScheduleSyncOutcome {
            assignments_total: assignments.len(),
            schedules_created: 0,
            capacity: 0,
        });
    }

    let blocked_by_day = blocked_lesson_periods(periods, &TEACHING_DAYS);
    let classes = build_class_inputs(classrooms, &assignments);
    let rows = build_timetable(&classes, &TEACHING_DAYS, &lesson_slot_ids, &blocked_by_day);
    replace_schedules(tx, &assignments, classrooms, &rows).await?;

    let free_per_class: usize = TEACHING_DAYS
        .iter()
        .map(|day| {
            lesson_slot_ids
                .iter()
                .filter(|id| !blocked_by_day.get(day).is_some_and(|set| set.contains(id)))
                .count()
        })
        .sum();
    Ok(ScheduleSyncOutcome {
        assignments_total: assignments.len(),
        schedules_created: rows.len(),
        capacity: free_per_class * classrooms.len(),
    })
}
