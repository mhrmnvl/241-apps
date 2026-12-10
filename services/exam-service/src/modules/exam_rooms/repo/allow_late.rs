use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{NewExamSessionAuditLog, SessionAuditAction};

use super::audit::insert_audit_tx;

pub(crate) struct AllowLateOutcome {
    pub(crate) student_id: Uuid,
    pub(crate) allow_late_entry: bool,
    pub(crate) invalidated_user_id: Option<Uuid>,
}

async fn apply_late_for_session_tx(
    conn: &mut PgConnection,
    room_id: Uuid,
    seat_number: i32,
    active: Option<(Uuid, Uuid, Uuid)>,
    actor_id: Uuid,
    reason: &str,
) -> Result<Option<Uuid>, ExamError> {
    if let Some((session_id, schedule_id, user_id)) = active {
        sqlx::query(
            "UPDATE exam_sessions SET allow_late_entry = TRUE, updated_at = NOW() WHERE id = $1",
        )
        .bind(session_id)
        .execute(&mut *conn)
        .await?;
        insert_audit_tx(
            conn,
            &NewExamSessionAuditLog {
                session_id: Some(session_id),
                room_id: Some(room_id),
                schedule_id: Some(schedule_id),
                action: SessionAuditAction::AllowLateEntry,
                actor_id,
                reason: reason.to_owned(),
                metadata: json!({ "roomId": room_id, "seatNumber": seat_number }),
            },
        )
        .await?;
        return Ok(Some(user_id));
    }
    insert_audit_tx(
        conn,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(room_id),
            schedule_id: None,
            action: SessionAuditAction::AllowLateEntry,
            actor_id,
            reason: reason.to_owned(),
            metadata: json!({
                "roomId": room_id,
                "seatNumber": seat_number,
                "sessionStarted": false
            }),
        },
    )
    .await?;
    Ok(None)
}

pub(crate) async fn allow_late_entry_atomic(
    pool: &PgPool,
    event_id: Uuid,
    room_id: Uuid,
    student_id: Uuid,
    actor_id: Uuid,
    reason: &str,
) -> Result<AllowLateOutcome, ExamError> {
    let mut tx = pool.begin().await?;
    let seat_row: Option<(Uuid, i32)> = sqlx::query_as(
        "SELECT id, seat_number FROM exam_room_seats
         WHERE event_id = $1 AND student_id = $2 AND room_id = $3 FOR UPDATE",
    )
    .bind(event_id)
    .bind(student_id)
    .bind(room_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((seat_id, seat_number)) = seat_row else {
        return Err(ExamError::not_found("Siswa tidak terdaftar di ruangan ini"));
    };
    let active: Option<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, schedule_id, user_id FROM exam_sessions
         WHERE room_id = $1 AND student_id = $2 AND status = 'IN_PROGRESS'
         ORDER BY started_at DESC, id ASC LIMIT 1 FOR UPDATE",
    )
    .bind(room_id)
    .bind(student_id)
    .fetch_optional(&mut *tx)
    .await?;
    sqlx::query("UPDATE exam_room_seats SET allow_late_entry = TRUE WHERE id = $1")
        .bind(seat_id)
        .execute(&mut *tx)
        .await?;
    let invalidated_user_id =
        apply_late_for_session_tx(&mut tx, room_id, seat_number, active, actor_id, reason).await?;
    tx.commit().await?;
    Ok(AllowLateOutcome {
        student_id,
        allow_late_entry: true,
        invalidated_user_id,
    })
}
