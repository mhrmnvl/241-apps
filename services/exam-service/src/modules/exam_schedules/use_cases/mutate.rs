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
use crate::modules::exam_schedules::repo::window::{ScheduleWindowFields, UpdateWindowOutcome};
use crate::modules::exam_schedules::repo::write::CancelOutcome;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::assert_manageable_schedule;

const HAS_SESSIONS_CANCEL_MESSAGE: &str = "Jadwal sudah punya sesi dan tidak bisa dibatalkan";
const HAS_MAKEUPS_CANCEL_MESSAGE: &str =
    "Jadwal sudah punya susulan aktif dan tidak bisa dibatalkan";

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

fn map_update_outcome(outcome: UpdateWindowOutcome) -> Result<ExamSchedule, ExamError> {
    match outcome {
        UpdateWindowOutcome::Updated(updated) => Ok(*updated),
        UpdateWindowOutcome::NotFound => Err(ExamError::not_found("Jadwal tidak ditemukan")),
        UpdateWindowOutcome::Cancelled => {
            Err(ExamError::conflict("SCHEDULE_CANCELLED", CANCELLED_MESSAGE))
        }
        UpdateWindowOutcome::HasSessionsExtendOnly => Err(ExamError::conflict(
            "SCHEDULE_HAS_SESSIONS",
            EXTEND_ONLY_MESSAGE,
        )),
        UpdateWindowOutcome::MakeupTypeMismatch => Err(ExamError::bad_request(
            "Jenis ujian susulan sama dengan ujian utama",
        )),
        UpdateWindowOutcome::MakeupStartsBeforeOriginal => Err(ExamError::bad_request(
            "Susulan harus dimulai setelah ujian utama berakhir",
        )),
        UpdateWindowOutcome::OriginalOverlapsMakeup => Err(ExamError::conflict(
            "MAKEUP_OVERLAP",
            "Ujian utama tidak bisa diperpanjang melewati susulan",
        )),
    }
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
    let outcome = repo::window::update_window(&state.pool, id, &next).await?;
    map_update_outcome(outcome)
}

pub(crate) async fn cancel_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), ExamError> {
    let _existing = assert_manageable_schedule(state, user, id).await?;
    match repo::write::cancel(&state.pool, id).await? {
        CancelOutcome::CancelledOk => Ok(()),
        CancelOutcome::NotFound => Err(ExamError::not_found("Jadwal tidak ditemukan")),
        CancelOutcome::AlreadyCancelled => {
            Err(ExamError::conflict("SCHEDULE_CANCELLED", CANCELLED_MESSAGE))
        }
        CancelOutcome::HasSessions => Err(ExamError::conflict(
            "SCHEDULE_HAS_SESSIONS",
            HAS_SESSIONS_CANCEL_MESSAGE,
        )),
        CancelOutcome::HasLiveMakeups => Err(ExamError::conflict(
            "SCHEDULE_HAS_MAKEUPS",
            HAS_MAKEUPS_CANCEL_MESSAGE,
        )),
    }
}
