use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::report_rules::report_locked_error;
use crate::modules::exam_rooms::domain::reports::{
    ExamRoomReportAbsence, NewExamRoomReportAbsence,
};
use crate::modules::exam_schedules::MakeupReason;

#[derive(sqlx::FromRow)]
struct AbsenceRow {
    id: Uuid,
    report_id: Uuid,
    student_id: Uuid,
    schedule_id: Uuid,
    reason: String,
    note: Option<String>,
    recorded_by: Uuid,
    updated_at: DateTime<Utc>,
}

impl TryFrom<AbsenceRow> for ExamRoomReportAbsence {
    type Error = ExamError;

    fn try_from(r: AbsenceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            report_id: r.report_id,
            student_id: r.student_id,
            schedule_id: r.schedule_id,
            reason: MakeupReason::from_str(&r.reason)?,
            note: r.note,
            recorded_by: r.recorded_by,
            updated_at: r.updated_at,
        })
    }
}

pub(crate) async fn assert_draft_report_tx(
    conn: &mut sqlx::PgConnection,
    report_id: Uuid,
) -> Result<(), ExamError> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_room_reports WHERE id = $1 FOR UPDATE")
            .bind(report_id)
            .fetch_optional(conn)
            .await?;
    if status.as_deref() != Some("DRAFT") {
        return Err(report_locked_error());
    }
    Ok(())
}

pub(crate) async fn record_absence(
    pool: &PgPool,
    input: &NewExamRoomReportAbsence,
) -> Result<ExamRoomReportAbsence, ExamError> {
    let mut tx = pool.begin().await?;
    assert_draft_report_tx(&mut tx, input.report_id).await?;
    let row: AbsenceRow = sqlx::query_as(
        "INSERT INTO exam_room_report_absences
         (report_id, student_id, schedule_id, reason, note, recorded_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (report_id, student_id, schedule_id) DO UPDATE
         SET reason = EXCLUDED.reason,
             note = EXCLUDED.note,
             recorded_by = EXCLUDED.recorded_by,
             updated_at = NOW()
         RETURNING id, report_id, student_id, schedule_id, reason, note, recorded_by, updated_at",
    )
    .bind(input.report_id)
    .bind(input.student_id)
    .bind(input.schedule_id)
    .bind(input.reason.as_str())
    .bind(&input.note)
    .bind(input.recorded_by)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    row.try_into()
}

pub(crate) async fn list_absences_by_report(
    pool: &PgPool,
    report_id: Uuid,
) -> Result<Vec<ExamRoomReportAbsence>, ExamError> {
    let rows: Vec<AbsenceRow> = sqlx::query_as(
        "SELECT id, report_id, student_id, schedule_id, reason, note, recorded_by, updated_at
         FROM exam_room_report_absences WHERE report_id = $1
         ORDER BY updated_at ASC, id ASC",
    )
    .bind(report_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn list_absences_by_schedule_student(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Vec<ExamRoomReportAbsence>, ExamError> {
    let rows: Vec<AbsenceRow> = sqlx::query_as(
        "SELECT id, report_id, student_id, schedule_id, reason, note, recorded_by, updated_at
         FROM exam_room_report_absences
         WHERE schedule_id = $1 AND student_id = $2
         ORDER BY updated_at ASC, id ASC",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn list_absences_by_schedule_students(
    pool: &PgPool,
    schedule_id: Uuid,
    student_ids: &[Uuid],
) -> Result<Vec<ExamRoomReportAbsence>, ExamError> {
    if student_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<AbsenceRow> = sqlx::query_as(
        "SELECT id, report_id, student_id, schedule_id, reason, note, recorded_by, updated_at
         FROM exam_room_report_absences
         WHERE schedule_id = $1 AND student_id = ANY($2)
         ORDER BY updated_at ASC, id ASC",
    )
    .bind(schedule_id)
    .bind(student_ids)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}
