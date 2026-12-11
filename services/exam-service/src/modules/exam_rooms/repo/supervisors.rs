use jiff::Timestamp;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{
    ExamRoomSupervisor, NewExamSessionAuditLog, SessionAuditAction,
};

use super::audit::insert_audit_tx;

#[derive(sqlx::FromRow)]
struct SupervisorRow {
    id: Uuid,
    room_id: Uuid,
    starts_at: jiff_sqlx::Timestamp,
    ends_at: jiff_sqlx::Timestamp,
    scheduled_user_id: Option<Uuid>,
    actual_user_id: Option<Uuid>,
    substituted_by_admin_id: Option<Uuid>,
    substitute_reason: Option<String>,
    substituted_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
}

impl From<SupervisorRow> for ExamRoomSupervisor {
    fn from(r: SupervisorRow) -> Self {
        Self {
            id: r.id,
            room_id: r.room_id,
            starts_at: r.starts_at.to_jiff(),
            ends_at: r.ends_at.to_jiff(),
            scheduled_user_id: r.scheduled_user_id,
            actual_user_id: r.actual_user_id,
            substituted_by_admin_id: r.substituted_by_admin_id,
            substitute_reason: r.substitute_reason,
            substituted_at: r.substituted_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: r.created_at.to_jiff(),
        }
    }
}

pub(crate) async fn assign_supervisor_with_audit(
    pool: &PgPool,
    room_id: Uuid,
    scheduled_user_id: Option<Uuid>,
    starts_at: Timestamp,
    ends_at: Timestamp,
    actor_id: Uuid,
    reason: &str,
) -> Result<ExamRoomSupervisor, ExamError> {
    let mut tx = pool.begin().await?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM exam_rooms WHERE id = $1 FOR UPDATE")
            .bind(room_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(ExamError::not_found("Ruangan ujian tidak ditemukan"));
    }
    let row: SupervisorRow = sqlx::query_as(
        "INSERT INTO exam_room_supervisors (room_id, starts_at, ends_at, scheduled_user_id, actual_user_id)
         VALUES ($1, $2, $3, $4, $4) RETURNING *",
    )
    .bind(room_id)
    .bind(jiff_sqlx::Timestamp::from(starts_at))
    .bind(jiff_sqlx::Timestamp::from(ends_at))
    .bind(scheduled_user_id)
    .fetch_one(&mut *tx)
    .await?;
    let slot: ExamRoomSupervisor = row.into();
    insert_audit_tx(
        &mut tx,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(room_id),
            schedule_id: None,
            action: SessionAuditAction::AssignSupervisor,
            actor_id,
            reason: reason.to_owned(),
            metadata: json!({
                "slotId": slot.id,
                "scheduledUserId": slot.scheduled_user_id,
                "startsAt": slot.starts_at.to_string(),
                "endsAt": slot.ends_at.to_string(),
            }),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(slot)
}

pub(crate) async fn list_supervisors(
    pool: &PgPool,
    room_id: Uuid,
) -> Result<Vec<ExamRoomSupervisor>, ExamError> {
    let rows: Vec<SupervisorRow> = sqlx::query_as(
        "SELECT * FROM exam_room_supervisors WHERE room_id = $1 ORDER BY starts_at ASC, id ASC",
    )
    .bind(room_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_supervisors_for_rooms(
    pool: &PgPool,
    room_ids: &[Uuid],
) -> Result<Vec<ExamRoomSupervisor>, ExamError> {
    if room_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SupervisorRow> = sqlx::query_as(
        "SELECT * FROM exam_room_supervisors WHERE room_id = ANY($1) ORDER BY starts_at ASC, id ASC",
    )
    .bind(room_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn find_supervisor_slot_for_user(
    pool: &PgPool,
    room_id: Uuid,
    user_id: Uuid,
    at: Timestamp,
) -> Result<Option<ExamRoomSupervisor>, ExamError> {
    let row: Option<SupervisorRow> = sqlx::query_as(
        "SELECT * FROM exam_room_supervisors
         WHERE room_id = $1 AND actual_user_id = $2 AND starts_at <= $3 AND ends_at > $3
         ORDER BY starts_at ASC, id ASC LIMIT 1",
    )
    .bind(room_id)
    .bind(user_id)
    .bind(jiff_sqlx::Timestamp::from(at))
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn substitute_supervisor(
    pool: &PgPool,
    room_id: Uuid,
    slot_id: Uuid,
    actual_user_id: Uuid,
    actor_id: Uuid,
    reason: &str,
    at: Timestamp,
) -> Result<Option<ExamRoomSupervisor>, ExamError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_room_supervisors WHERE id = $1 AND room_id = $2 FOR UPDATE",
    )
    .bind(slot_id)
    .bind(room_id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Ok(None);
    }
    let updated: SupervisorRow = sqlx::query_as(
        "UPDATE exam_room_supervisors
         SET actual_user_id = $2, substituted_by_admin_id = $3,
             substitute_reason = $4, substituted_at = $5
         WHERE id = $1 RETURNING *",
    )
    .bind(slot_id)
    .bind(actual_user_id)
    .bind(actor_id)
    .bind(reason)
    .bind(jiff_sqlx::Timestamp::from(at))
    .fetch_one(&mut *tx)
    .await?;
    let slot: ExamRoomSupervisor = updated.into();
    insert_audit_tx(
        &mut tx,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(slot.room_id),
            schedule_id: None,
            action: SessionAuditAction::SubstituteSupervisor,
            actor_id,
            reason: reason.to_owned(),
            metadata: json!({
                "slotId": slot.id,
                "scheduledUserId": slot.scheduled_user_id,
                "actualUserId": slot.actual_user_id,
            }),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Some(slot))
}
