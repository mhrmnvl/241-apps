use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::{
    ActivityEventRef, ActivityRuleCheck, ActivityTokenMode, assert_type_allowed,
};
use crate::modules::exam_schedules::domain::{
    CANCELLED_MESSAGE, EXTEND_ONLY_MESSAGE, ExamSchedule, ExamScheduleKind, ExamScheduleStatus,
    ScheduleWindow, assert_post_session_patch_allowed, validate_min_submit_minutes,
    validate_schedule_window,
};
use crate::modules::exam_schedules::dtos::{EventPatch, UpdateExamScheduleRequest};
use crate::modules::exam_schedules::repo;
use crate::modules::exam_schedules::repo::write::ScheduleWindowFields;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::assert_manageable_schedule;

const HAS_SESSIONS_CANCEL_MESSAGE: &str = "Jadwal sudah punya sesi dan tidak bisa dibatalkan";

async fn assert_makeup_window_rules(
    state: &ExamState,
    existing: &ExamSchedule,
    fields: &ScheduleWindowFields,
) -> Result<(), ExamError> {
    if existing.kind == ExamScheduleKind::Makeup
        && let Some(orig_id) = existing.makeup_of_id
    {
        if fields.exam_type != existing.exam_type {
            return Err(ExamError::bad_request(
                "Jenis ujian susulan sama dengan ujian utama",
            ));
        }
        if let Some(original) = repo::read::find_by_id(&state.pool, orig_id).await?
            && fields.starts_at < original.ends_at
        {
            return Err(ExamError::bad_request(
                "Susulan harus dimulai setelah ujian utama berakhir",
            ));
        }
        return Ok(());
    }
    let makeups = repo::read::find_makeups_of(&state.pool, existing.id).await?;
    if makeups
        .iter()
        .any(|m| m.status == ExamScheduleStatus::Scheduled && fields.ends_at > m.starts_at)
    {
        return Err(ExamError::conflict(
            "MAKEUP_OVERLAP",
            "Ujian utama tidak bisa diperpanjang melewati susulan",
        ));
    }
    Ok(())
}

async fn load_event(
    state: &ExamState,
    event_id: Option<Uuid>,
) -> Result<Option<ActivityEventRef>, ExamError> {
    let Some(id) = event_id else {
        return Ok(None);
    };
    let found = repo::find_event_ref(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan ujian tidak ditemukan"))?;
    Ok(Some(found))
}

async fn validate_update(
    state: &ExamState,
    user: &AuthenticatedUser,
    existing: &ExamSchedule,
    next: &ScheduleWindowFields,
    event: Option<&ActivityEventRef>,
) -> Result<(), ExamError> {
    if repo::sessions::has_sessions(&state.pool, existing.id).await? {
        assert_post_session_patch_allowed(
            existing,
            next.starts_at,
            next.ends_at,
            next.duration_minutes,
            next.exam_type,
            next.event_id,
        )?;
    }
    validate_schedule_window(ScheduleWindow {
        starts_at: next.starts_at,
        ends_at: next.ends_at,
        duration_minutes: next.duration_minutes,
    })?;
    assert_makeup_window_rules(state, existing, next).await?;
    if existing.kind != ExamScheduleKind::Makeup {
        assert_type_allowed(&ActivityRuleCheck {
            exam_type: next.exam_type,
            preset_name: next.exam_type,
            token_mode: ActivityTokenMode::Rotating,
            manage_all: has_permission(user, "exam-schedules.manage-all"),
            can_manage_events: has_permission(user, "exam-events.manage"),
            event,
            event_id: next.event_id,
            semester_id: existing.semester_id,
            starts_at: next.starts_at,
            ends_at: next.ends_at,
        })?;
    }
    Ok(())
}

pub(crate) async fn update_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
    req: UpdateExamScheduleRequest,
) -> Result<ExamSchedule, ExamError> {
    validate_min_submit_minutes(req.min_submit_minutes)?;
    let existing = assert_manageable_schedule(state, user, id).await?;
    if existing.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::conflict("SCHEDULE_CANCELLED", CANCELLED_MESSAGE));
    }
    let event_id = match req.event_id {
        EventPatch::Keep => existing.event_id,
        EventPatch::Set(explicit) => explicit,
    };
    let event = load_event(state, event_id).await?;
    let next = ScheduleWindowFields {
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        duration_minutes: req.duration_minutes,
        min_submit_minutes: req
            .min_submit_minutes
            .unwrap_or(existing.min_submit_minutes),
        exam_type: req.exam_type,
        event_id,
    };
    validate_update(state, user, &existing, &next, event.as_ref()).await?;
    if let Some(updated) = repo::write::update_window(&state.pool, id, &next).await? {
        return Ok(updated);
    }
    if repo::sessions::has_sessions(&state.pool, id).await? {
        return Err(ExamError::conflict(
            "SCHEDULE_HAS_SESSIONS",
            EXTEND_ONLY_MESSAGE,
        ));
    }
    Err(ExamError::conflict("SCHEDULE_CANCELLED", CANCELLED_MESSAGE))
}

pub(crate) async fn cancel_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), ExamError> {
    let _existing = assert_manageable_schedule(state, user, id).await?;
    if repo::sessions::has_sessions(&state.pool, id).await? {
        return Err(ExamError::conflict(
            "SCHEDULE_HAS_SESSIONS",
            HAS_SESSIONS_CANCEL_MESSAGE,
        ));
    }
    if repo::write::cancel(&state.pool, id).await? {
        return Ok(());
    }
    if repo::sessions::has_sessions(&state.pool, id).await? {
        return Err(ExamError::conflict(
            "SCHEDULE_HAS_SESSIONS",
            HAS_SESSIONS_CANCEL_MESSAGE,
        ));
    }
    Err(ExamError::conflict("SCHEDULE_CANCELLED", CANCELLED_MESSAGE))
}
