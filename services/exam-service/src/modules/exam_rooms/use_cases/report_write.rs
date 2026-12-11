use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::report_rules::{
    assert_verifiable_status, report_locked_error, validate_incident_notes,
};
use crate::modules::exam_rooms::domain::reports::{ExamRoomReportDraft, RoomReportStatus};
use crate::modules::exam_rooms::dtos::{RoomReportDto, UpdateRoomReportRequest};
use crate::modules::exam_rooms::repo;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::report_context::{load_editable_context, load_report_context, report_audit_reason};
use super::report_view::get_room_report;
use super::{PERM_MANAGE_ALL, audit_mirror};

async fn reopen_report_for_coordinator(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    draft: &ExamRoomReportDraft,
) -> Result<(), ExamError> {
    let ctx = load_report_context(&state.pool, user, room_id, slot_id).await?;
    let actor_id = user.user_uuid()?;
    let reason = report_audit_reason(&ctx.slot);
    let (_, reopened_from) = repo::report_draft::reopen_and_save_report(
        &state.pool,
        ctx.report.id,
        ctx.room.id,
        actor_id,
        &reason,
        draft,
    )
    .await?;
    if let Some(prev) = reopened_from {
        audit_mirror(
            state,
            actor_id,
            "exam.room_report.reopen",
            "exam_room_report",
            ctx.report.id,
            json!({
                "roomId": ctx.room.id,
                "slotId": ctx.slot.id,
                "previousStatus": prev.as_str(),
            }),
        )
        .await;
    }
    Ok(())
}

pub(crate) async fn save_room_report(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    req: UpdateRoomReportRequest,
    now: DateTime<Utc>,
) -> Result<RoomReportDto, ExamError> {
    let notes_patch = req.incident_notes.into_option();
    if let Some(Some(ref notes)) = notes_patch {
        validate_incident_notes(notes)?;
    }
    let draft = ExamRoomReportDraft {
        condition: req.condition,
        incident_notes: notes_patch,
    };
    if req.reopen == Some(true) {
        if has_permission(user, PERM_MANAGE_ALL) {
            reopen_report_for_coordinator(state, user, room_id, slot_id, &draft).await?;
        } else {
            let ctx = load_report_context(&state.pool, user, room_id, slot_id).await?;
            if ctx.report.status != RoomReportStatus::Draft {
                return Err(report_locked_error());
            }
            let editable = load_editable_context(&state.pool, user, room_id, slot_id, now).await?;
            repo::report_draft::save_report_draft(&state.pool, editable.report.id, &draft).await?;
        }
    } else {
        let ctx = load_editable_context(&state.pool, user, room_id, slot_id, now).await?;
        repo::report_draft::save_report_draft(&state.pool, ctx.report.id, &draft).await?;
    }
    get_room_report(state, user, room_id, slot_id).await
}

pub(crate) async fn verify_room_report(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    now: DateTime<Utc>,
) -> Result<RoomReportDto, ExamError> {
    if !has_permission(user, PERM_MANAGE_ALL) {
        return Err(ExamError::forbidden_code(
            "REPORT_VERIFY_FORBIDDEN",
            "Hanya koordinator yang boleh memverifikasi berita acara",
        ));
    }
    let ctx = load_report_context(&state.pool, user, room_id, slot_id).await?;
    assert_verifiable_status(ctx.report.status)?;
    let actor_id = user.user_uuid()?;
    let reason = report_audit_reason(&ctx.slot);
    repo::report_draft::verify_report_tx(
        &state.pool,
        ctx.report.id,
        ctx.room.id,
        actor_id,
        now,
        &reason,
    )
    .await?;
    audit_mirror(
        state,
        actor_id,
        "exam.room_report.verify",
        "exam_room_report",
        ctx.report.id,
        json!({ "roomId": ctx.room.id, "slotId": ctx.slot.id }),
    )
    .await;
    get_room_report(state, user, room_id, slot_id).await
}
