use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::ScheduleParticipant;

use super::{ParticipantRowDb, dedup_uuids};

pub(crate) async fn list_participants(
    pool: &PgPool,
    schedule_id: Uuid,
) -> Result<Vec<ScheduleParticipant>, ExamError> {
    let rows: Vec<ParticipantRowDb> = sqlx::query_as(
        "SELECT schedule_id, student_id, reason, note, added_by_id, created_at
         FROM exam_schedule_participants
         WHERE schedule_id = $1
         ORDER BY created_at ASC, id ASC",
    )
    .bind(schedule_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(ParticipantRowDb::into_entity)
        .collect()
}

pub(crate) async fn find_participation(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Option<ScheduleParticipant>, ExamError> {
    let row: Option<ParticipantRowDb> = sqlx::query_as(
        "SELECT schedule_id, student_id, reason, note, added_by_id, created_at
         FROM exam_schedule_participants
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    row.map(ParticipantRowDb::into_entity).transpose()
}

pub(crate) async fn remove_participant(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<bool, ExamError> {
    let res = sqlx::query(
        "DELETE FROM exam_schedule_participants p
         WHERE p.schedule_id = $1
           AND p.student_id = $2
           AND NOT EXISTS (
               SELECT 1 FROM exam_sessions s
               WHERE s.schedule_id = p.schedule_id AND s.student_id = p.student_id
           )",
    )
    .bind(schedule_id)
    .bind(student_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn list_participant_student_ids_for_schedules(
    pool: &PgPool,
    schedule_ids: &[Uuid],
) -> Result<HashSet<Uuid>, ExamError> {
    let unique = dedup_uuids(schedule_ids);
    if unique.is_empty() {
        return Ok(HashSet::new());
    }
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT student_id FROM exam_schedule_participants WHERE schedule_id = ANY($1)",
    )
    .bind(&unique)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().collect())
}
