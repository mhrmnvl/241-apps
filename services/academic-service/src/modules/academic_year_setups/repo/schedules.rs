use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::Teachers;
use crate::modules::{
    academic_year_setups::domain::{SetupCopyResultDto, SetupRefusalDto},
    schedules::{find_slot_conflict_tx, place_schedule_tx},
};
use crate::shared::day::Day;

#[derive(sqlx::FromRow)]
struct LessonRow {
    assignment: Option<Uuid>,
    employee: Uuid,
    classroom: Option<Uuid>,
    code: String,
    subject_name: String,
    day: String,
    slot: Uuid,
    lesson: String,
    room: Option<String>,
    present: bool,
}

const LESSONS:&str="SELECT dest.id AS assignment,coalesce(dest.employee_id,a.employee_id) AS employee,d.id AS classroom,
    c.code,s.name AS subject_name,j.day,t.id AS slot,t.name AS lesson,j.room,
    EXISTS(SELECT 1 FROM schedules current_lesson WHERE current_lesson.teaching_assignment_id=dest.id
        AND current_lesson.day=j.day AND current_lesson.time_slot_id=t.id AND current_lesson.deleted_at IS NULL) AS present
    FROM schedules j JOIN teaching_assignments a ON a.id=j.teaching_assignment_id
    JOIN classrooms c ON c.id=a.classroom_id JOIN subjects s ON s.id=a.subject_id
    JOIN semesters src ON src.id=a.semester_id AND src.academic_year_id=c.academic_year_id
    JOIN semesters dst ON dst.id=$2 JOIN time_slots t ON t.id=j.time_slot_id
    LEFT JOIN classrooms d ON d.academic_year_id=dst.academic_year_id AND d.grade_id=c.grade_id AND d.code=c.code AND d.deleted_at IS NULL
    LEFT JOIN LATERAL (SELECT x.id,x.employee_id FROM teaching_assignments x
        WHERE x.classroom_id=d.id AND x.subject_id=s.id AND x.semester_id=$2 AND x.deleted_at IS NULL AND s.deleted_at IS NULL
        ORDER BY (x.employee_id=a.employee_id) DESC,x.id LIMIT 1 FOR SHARE) dest ON true
    WHERE a.semester_id=$1 AND j.deleted_at IS NULL AND a.deleted_at IS NULL AND c.deleted_at IS NULL AND t.deleted_at IS NULL
    ORDER BY c.code,j.day,t.\"order\",j.id FOR SHARE OF j,a,c,s,t";

async fn place(
    tx: &mut Transaction<'_, Postgres>,
    row: &LessonRow,
    target: Uuid,
    day: Day,
) -> Result<Result<bool, &'static str>, AppError> {
    let (Some(id), Some(classroom)) = (row.assignment, row.classroom) else {
        return Ok(Err("ASSIGNMENT_MISSING"));
    };
    if row.present {
        return Ok(Ok(false));
    }
    for (column, key, reason) in [
        ("classroom_id", classroom, "CLASSROOM_BUSY"),
        ("employee_id", row.employee, "TEACHER_BUSY"),
    ] {
        if find_slot_conflict_tx(tx, column, key, target, row.slot, day)
            .await?
            .is_some()
        {
            return Ok(Err(reason));
        }
    }
    Ok(Ok(place_schedule_tx(
        tx,
        id,
        row.slot,
        &row.day,
        row.room.as_deref(),
    )
    .await?))
}

pub(super) async fn copy(
    tx: &mut Transaction<'_, Postgres>,
    source: Uuid,
    target: Uuid,
    people: &Teachers,
) -> Result<SetupCopyResultDto, AppError> {
    let rows: Vec<LessonRow> = sqlx::query_as(LESSONS)
        .bind(source)
        .bind(target)
        .fetch_all(&mut **tx)
        .await?;
    let mut result = SetupCopyResultDto::default();
    for row in rows {
        let day = Day::from_db(&row.day)?;
        match place(tx, &row, target, day).await? {
            Ok(created) => result.record(created),
            Err(reason) => result.refused.push(SetupRefusalDto {
                reason,
                classroom_code: row.code,
                subject_name: Some(row.subject_name),
                teacher_name: people.get(&row.employee).map(|u| u.name.clone()),
                day: Some(day),
                lesson: Some(row.lesson),
            }),
        }
    }
    Ok(result)
}
