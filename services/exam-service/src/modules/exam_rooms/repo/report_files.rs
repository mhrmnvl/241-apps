use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::report_rules::{
    assert_replaceable_status, report_locked_error,
};
use crate::modules::exam_rooms::domain::reports::{
    ExamRoomReport, ExamRoomReportAttachment, RoomReportStatus,
};
use crate::modules::exam_rooms::domain::{NewExamSessionAuditLog, SessionAuditAction};

use super::audit::insert_audit_tx;
use super::report_draft::lock_report_state;
use super::reports::{REPORT_COLS, ReportRow};

async fn update_submit_row_tx(
    conn: &mut PgConnection,
    report_id: Uuid,
    actor_id: Uuid,
    at: Timestamp,
    attachment: &ExamRoomReportAttachment,
) -> Result<ExamRoomReport, AppError> {
    let sql = format!(
        "UPDATE exam_room_reports
         SET status = 'SUBMITTED', submitted_by_user_id = $2, submitted_at = $3,
             attachment_storage_key = $4, attachment_mime_type = $5,
             attachment_size_bytes = $6, attachment_original_name = $7,
             attachment_uploaded_by_id = $8, attachment_uploaded_at = $9,
             updated_at = now()
         WHERE id = $1 AND status = 'DRAFT'
         RETURNING {REPORT_COLS}"
    );
    sqlx::query_as::<_, ReportRow>(sqlx::AssertSqlSafe(sql))
        .bind(report_id)
        .bind(actor_id)
        .bind(jiff_sqlx::Timestamp::from(at))
        .bind(&attachment.storage_key)
        .bind(&attachment.mime_type)
        .bind(attachment.size_bytes)
        .bind(&attachment.original_name)
        .bind(attachment.uploaded_by_id)
        .bind(jiff_sqlx::Timestamp::from(attachment.uploaded_at))
        .fetch_one(conn)
        .await?
        .try_into()
}

pub(crate) async fn submit_report_tx(
    pool: &PgPool,
    report_id: Uuid,
    room_id: Uuid,
    actor_id: Uuid,
    at: Timestamp,
    attachment: &ExamRoomReportAttachment,
    audit_reason: &str,
) -> Result<(ExamRoomReport, Option<String>), AppError> {
    let mut tx = pool.begin().await?;
    let (status, prev_key, _, _) = lock_report_state(&mut tx, report_id).await?;
    if status != RoomReportStatus::Draft {
        return Err(report_locked_error());
    }
    let updated = update_submit_row_tx(&mut tx, report_id, actor_id, at, attachment).await?;
    insert_audit_tx(
        &mut tx,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(room_id),
            schedule_id: None,
            action: SessionAuditAction::SubmitRoomReport,
            actor_id,
            reason: audit_reason.to_owned(),
            metadata: json!({
                "reportId": report_id,
                "condition": updated.condition.as_str(),
                "fileMimeType": attachment.mime_type,
                "fileSizeBytes": attachment.size_bytes,
            }),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((updated, prev_key))
}

async fn update_attachment_row_tx(
    conn: &mut PgConnection,
    report_id: Uuid,
    attachment: &ExamRoomReportAttachment,
) -> Result<ExamRoomReport, AppError> {
    let sql = format!(
        "UPDATE exam_room_reports
         SET attachment_storage_key = $2, attachment_mime_type = $3,
             attachment_size_bytes = $4, attachment_original_name = $5,
             attachment_uploaded_by_id = $6, attachment_uploaded_at = $7,
             updated_at = now()
         WHERE id = $1 AND status = 'SUBMITTED'
         RETURNING {REPORT_COLS}"
    );
    sqlx::query_as::<_, ReportRow>(sqlx::AssertSqlSafe(sql))
        .bind(report_id)
        .bind(&attachment.storage_key)
        .bind(&attachment.mime_type)
        .bind(attachment.size_bytes)
        .bind(&attachment.original_name)
        .bind(attachment.uploaded_by_id)
        .bind(jiff_sqlx::Timestamp::from(attachment.uploaded_at))
        .fetch_one(conn)
        .await?
        .try_into()
}

pub(crate) async fn replace_report_attachment_tx(
    pool: &PgPool,
    report_id: Uuid,
    room_id: Uuid,
    actor_id: Uuid,
    attachment: &ExamRoomReportAttachment,
    audit_reason: &str,
) -> Result<(ExamRoomReport, Option<String>), AppError> {
    let mut tx = pool.begin().await?;
    let (status, prev_key, _, _) = lock_report_state(&mut tx, report_id).await?;
    assert_replaceable_status(status)?;
    let updated = update_attachment_row_tx(&mut tx, report_id, attachment).await?;
    insert_audit_tx(
        &mut tx,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(room_id),
            schedule_id: None,
            action: SessionAuditAction::ReplaceRoomReportFile,
            actor_id,
            reason: audit_reason.to_owned(),
            metadata: json!({
                "reportId": report_id,
                "fileMimeType": attachment.mime_type,
                "fileSizeBytes": attachment.size_bytes,
            }),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((updated, prev_key))
}
