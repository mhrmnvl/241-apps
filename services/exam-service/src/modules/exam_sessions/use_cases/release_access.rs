use std::collections::HashSet;

use jiff::Timestamp;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use crate::modules::exam_rooms::RoomAccessService;
use crate::modules::exam_schedules::ExamSchedule;
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::shared::policy::{ExamCategory, category_of};
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

pub(crate) const PERM_RELEASE: &str = "exam-sessions.release";

fn runs_own_exam(user: &AuthenticatedUser, schedule: &ExamSchedule) -> Result<bool, AppError> {
    Ok(category_of(schedule.exam_type) == ExamCategory::NonExam
        && schedule.created_by_id == user.user_uuid()?)
}

pub(super) async fn assert_can_release(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule: &ExamSchedule,
    room_id: Option<Uuid>,
    now: Timestamp,
) -> Result<(), AppError> {
    match room_id {
        None if runs_own_exam(user, schedule)? => Ok(()),
        None => RoomAccessService::assert_can_act_without_room(user),
        Some(room_id) => {
            RoomAccessService::new(&state.pool)
                .assert_can_release(user, room_id, now)
                .await?;
            Ok(())
        }
    }
}

pub(super) async fn releasable_sessions(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule: &ExamSchedule,
    sessions: &[ExamSession],
    now: Timestamp,
) -> Result<HashSet<Uuid>, AppError> {
    if !has_permission(user, PERM_RELEASE) {
        return Ok(HashSet::new());
    }
    let running = || {
        sessions
            .iter()
            .filter(|s| s.status == ExamSessionStatus::InProgress)
    };
    let mut open_rooms = HashSet::new();
    for room_id in running().map(|s| s.room_id).collect::<HashSet<_>>() {
        match assert_can_release(state, user, schedule, room_id, now).await {
            Ok(()) => {
                open_rooms.insert(room_id);
            }
            Err(AppError::Forbidden(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(running()
        .filter(|s| open_rooms.contains(&s.room_id))
        .map(|s| s.id)
        .collect())
}
