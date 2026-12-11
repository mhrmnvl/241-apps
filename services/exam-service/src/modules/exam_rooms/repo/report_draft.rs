use std::str::FromStr;

use jiff::Timestamp;
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::report_rules::{
    assert_verifiable_status, report_locked_error,
};
use crate::modules::exam_rooms::domain::reports::{
    ExamRoomReport, ExamRoomReportDraft, RoomReportStatus,
};
use crate::modules::exam_rooms::domain::{NewExamSessionAuditLog, SessionAuditAction};

use super::audit::insert_audit_tx;
use super::reports::{REPORT_COLS, ReportRow};

pub(crate) async fn lock_report_state(
    conn: &mut PgConnection,
    report_id: Uuid,
) -> Result<(RoomReportStatus, Option<String>, String, Option<String>), ExamError> {
    let row: Option<(String, Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT status, attachment_storage_key, condition, incident_notes
         FROM exam_room_reports WHERE id = $1 FOR UPDATE",
    )
    .bind(report_id)
    .fetch_optional(conn)
    .await?;
    let Some((status_raw, key, condition, notes)) = row else {
        return Err(ExamError::not_found("Berita acara tidak ditemukan"));
    };
    Ok((
        RoomReportStatus::from_str(&status_raw)?,
        key,
        condition,
        notes,
    ))
}

pub(crate) async fn save_report_draft(
    pool: &PgPool,
    report_id: Uuid,
    draft: &ExamRoomReportDraft,
) -> Result<ExamRoomReport, ExamError> {
    let mut tx = pool.begin().await?;
    let (status, _, cur_cond, cur_notes) = lock_report_state(&mut tx, report_id).await?;
    if status != RoomReportStatus::Draft {
        return Err(report_locked_error());
    }
    let next_cond = draft.condition.map_or(cur_cond.as_str(), |c| c.as_str());
    let next_notes = draft.incident_notes.clone().unwrap_or(cur_notes);
    let sql = format!(
        "UPDATE exam_room_reports
         SET condition = $2, incident_notes = $3, updated_at = NOW()
         WHERE id = $1 AND status = 'DRAFT'
         RETURNING {REPORT_COLS}"
    );
    let updated: ReportRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(report_id)
        .bind(next_cond)
        .bind(next_notes)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    updated.try_into()
}

pub(crate) async fn reopen_and_save_report(
    pool: &PgPool,
    report_id: Uuid,
    room_id: Uuid,
    actor_id: Uuid,
    audit_reason: &str,
    draft: &ExamRoomReportDraft,
) -> Result<(ExamRoomReport, Option<RoomReportStatus>), ExamError> {
    let mut tx = pool.begin().await?;
    let (status, _, cur_cond, cur_notes) = lock_report_state(&mut tx, report_id).await?;
    let reopened_from = (status != RoomReportStatus::Draft).then_some(status);
    let next_cond = draft.condition.map_or(cur_cond.as_str(), |c| c.as_str());
    let next_notes = draft.incident_notes.clone().unwrap_or(cur_notes);
    let sql = format!(
        "UPDATE exam_room_reports
         SET status = 'DRAFT', submitted_by_user_id = NULL, submitted_at = NULL,
             verified_by_user_id = NULL, verified_at = NULL,
             condition = $2, incident_notes = $3, updated_at = NOW()
         WHERE id = $1 RETURNING {REPORT_COLS}"
    );
    let updated: ReportRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(report_id)
        .bind(next_cond)
        .bind(next_notes)
        .fetch_one(&mut *tx)
        .await?;
    if let Some(prev) = reopened_from {
        insert_audit_tx(
            &mut tx,
            &NewExamSessionAuditLog {
                session_id: None,
                room_id: Some(room_id),
                schedule_id: None,
                action: SessionAuditAction::ReopenRoomReport,
                actor_id,
                reason: audit_reason.to_owned(),
                metadata: json!({ "reportId": report_id, "previousStatus": prev.as_str() }),
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok((updated.try_into()?, reopened_from))
}

pub(crate) async fn verify_report_tx(
    pool: &PgPool,
    report_id: Uuid,
    room_id: Uuid,
    actor_id: Uuid,
    at: Timestamp,
    audit_reason: &str,
) -> Result<ExamRoomReport, ExamError> {
    let mut tx = pool.begin().await?;
    let (status, _, _, _) = lock_report_state(&mut tx, report_id).await?;
    assert_verifiable_status(status)?;
    let sql = format!(
        "UPDATE exam_room_reports
         SET status = 'VERIFIED', verified_by_user_id = $2, verified_at = $3, updated_at = NOW()
         WHERE id = $1 AND status = 'SUBMITTED'
         RETURNING {REPORT_COLS}"
    );
    let updated: ExamRoomReport = sqlx::query_as::<_, ReportRow>(sqlx::AssertSqlSafe(sql))
        .bind(report_id)
        .bind(actor_id)
        .bind(jiff_sqlx::Timestamp::from(at))
        .fetch_one(&mut *tx)
        .await?
        .try_into()?;
    insert_audit_tx(
        &mut tx,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(room_id),
            schedule_id: None,
            action: SessionAuditAction::VerifyRoomReport,
            actor_id,
            reason: audit_reason.to_owned(),
            metadata: json!({ "reportId": report_id }),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(updated)
}
