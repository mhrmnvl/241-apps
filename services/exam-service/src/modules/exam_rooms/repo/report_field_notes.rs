use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::reports::{
    ExamRoomFieldNote, ExamRoomFieldNoteWithSlot, NewExamRoomFieldNote,
};

use super::report_absences::assert_draft_report_tx;

#[derive(sqlx::FromRow)]
struct FieldNoteRow {
    id: Uuid,
    report_id: Uuid,
    student_id: Uuid,
    session_id: Option<Uuid>,
    category: String,
    note: String,
    recorded_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
}

impl From<FieldNoteRow> for ExamRoomFieldNote {
    fn from(r: FieldNoteRow) -> Self {
        Self {
            id: r.id,
            report_id: r.report_id,
            student_id: r.student_id,
            session_id: r.session_id,
            category: r.category,
            note: r.note,
            recorded_by_id: r.recorded_by_id,
            created_at: r.created_at.to_jiff(),
        }
    }
}

#[derive(sqlx::FromRow)]
struct FieldNoteWithSlotRow {
    id: Uuid,
    report_id: Uuid,
    student_id: Uuid,
    session_id: Option<Uuid>,
    category: String,
    note: String,
    recorded_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
    room_id: Uuid,
    supervisor_slot_id: Uuid,
}

pub(crate) async fn record_field_note(
    pool: &PgPool,
    input: &NewExamRoomFieldNote,
) -> Result<ExamRoomFieldNote, AppError> {
    let mut tx = pool.begin().await?;
    assert_draft_report_tx(&mut tx, input.report_id).await?;
    let row: FieldNoteRow = sqlx::query_as(
        "INSERT INTO exam_room_field_notes
         (report_id, student_id, session_id, category, note, recorded_by_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, report_id, student_id, session_id, category, note, recorded_by_id, created_at",
    )
    .bind(input.report_id)
    .bind(input.student_id)
    .bind(input.session_id)
    .bind(&input.category)
    .bind(&input.note)
    .bind(input.recorded_by_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.into())
}

pub(crate) async fn list_field_notes_by_report(
    pool: &PgPool,
    report_id: Uuid,
) -> Result<Vec<ExamRoomFieldNote>, AppError> {
    let rows: Vec<FieldNoteRow> = sqlx::query_as(
        "SELECT id, report_id, student_id, session_id, category, note, recorded_by_id, created_at
         FROM exam_room_field_notes WHERE report_id = $1
         ORDER BY created_at ASC, id ASC",
    )
    .bind(report_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_field_notes_for_slots(
    pool: &PgPool,
    slot_ids: &[Uuid],
) -> Result<Vec<ExamRoomFieldNoteWithSlot>, AppError> {
    if slot_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<FieldNoteWithSlotRow> = sqlx::query_as(
        "SELECT fn.id, fn.report_id, fn.student_id, fn.session_id, fn.category,
                fn.note, fn.recorded_by_id, fn.created_at,
                r.room_id, r.supervisor_slot_id
         FROM exam_room_field_notes fn
         JOIN exam_room_reports r ON r.id = fn.report_id
         WHERE r.supervisor_slot_id = ANY($1)
         ORDER BY fn.created_at ASC, fn.id ASC",
    )
    .bind(slot_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ExamRoomFieldNoteWithSlot {
            note: ExamRoomFieldNote {
                id: r.id,
                report_id: r.report_id,
                student_id: r.student_id,
                session_id: r.session_id,
                category: r.category,
                note: r.note,
                recorded_by_id: r.recorded_by_id,
                created_at: r.created_at.to_jiff(),
            },
            room_id: r.room_id,
            supervisor_slot_id: r.supervisor_slot_id,
        })
        .collect())
}
