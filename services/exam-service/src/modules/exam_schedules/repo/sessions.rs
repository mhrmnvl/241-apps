use std::collections::HashSet;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::{MakeupReason, Sitting, SittingStatus};

use super::dedup_uuids;

pub(crate) struct StudentSittingRow {
    pub(crate) schedule_id: Uuid,
    pub(crate) student_id: Uuid,
    pub(crate) sitting: Sitting,
}

pub(crate) struct ReportedAbsenceRow {
    pub(crate) student_id: Uuid,
    pub(crate) reason: MakeupReason,
    pub(crate) note: Option<String>,
}

#[derive(FromRow)]
struct SittingDbRow {
    schedule_id: Uuid,
    student_id: Uuid,
    status: String,
    submitted_at: Option<DateTime<Utc>>,
    answer_count: i64,
}

#[derive(FromRow)]
struct AbsenceDbRow {
    student_id: Uuid,
    reason: String,
    note: Option<String>,
}

pub(crate) async fn has_sessions(pool: &PgPool, schedule_id: Uuid) -> Result<bool, ExamError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM exam_sessions WHERE schedule_id = $1)")
            .bind(schedule_id)
            .fetch_one(pool)
            .await?;
    Ok(exists)
}

pub(crate) async fn ids_with_sessions(
    pool: &PgPool,
    schedule_ids: &[Uuid],
) -> Result<HashSet<Uuid>, ExamError> {
    let unique = dedup_uuids(schedule_ids);
    if unique.is_empty() {
        return Ok(HashSet::new());
    }
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT schedule_id FROM exam_sessions WHERE schedule_id = ANY($1)",
    )
    .bind(&unique)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().collect())
}

pub(crate) async fn has_session_for_student(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<bool, ExamError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM exam_sessions WHERE schedule_id = $1 AND student_id = $2
         )",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn list_sittings_for_students(
    pool: &PgPool,
    schedule_ids: &[Uuid],
    student_ids: &[Uuid],
) -> Result<Vec<StudentSittingRow>, ExamError> {
    let unique_schedules = dedup_uuids(schedule_ids);
    let unique_students = dedup_uuids(student_ids);
    if unique_schedules.is_empty() || unique_students.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SittingDbRow> = sqlx::query_as(
        "SELECT s.schedule_id,
                s.student_id,
                s.status,
                s.submitted_at,
                (SELECT COUNT(*) FROM exam_answers a WHERE a.session_id = s.id) AS answer_count
         FROM exam_sessions s
         WHERE s.schedule_id = ANY($1) AND s.student_id = ANY($2)",
    )
    .bind(&unique_schedules)
    .bind(&unique_students)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(StudentSittingRow {
                schedule_id: r.schedule_id,
                student_id: r.student_id,
                sitting: Sitting {
                    status: SittingStatus::from_str(&r.status)?,
                    submitted_at: r.submitted_at,
                    answer_count: r.answer_count,
                },
            })
        })
        .collect()
}

pub(crate) async fn list_absences_by_schedule_students(
    pool: &PgPool,
    schedule_id: Uuid,
    student_ids: &[Uuid],
) -> Result<Vec<ReportedAbsenceRow>, ExamError> {
    let unique = dedup_uuids(student_ids);
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<AbsenceDbRow> = sqlx::query_as(
        "SELECT student_id, reason, note
         FROM exam_room_report_absences
         WHERE schedule_id = $1 AND student_id = ANY($2)
         ORDER BY updated_at ASC, id ASC",
    )
    .bind(schedule_id)
    .bind(&unique)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(ReportedAbsenceRow {
                student_id: r.student_id,
                reason: MakeupReason::from_str(&r.reason)?,
                note: r.note,
            })
        })
        .collect()
}
