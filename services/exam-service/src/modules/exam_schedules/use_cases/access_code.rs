use platform_core::error::AppError;
use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::modules::exam_schedules::domain::{
    AccessCodeResult, ExamSchedule, ExamScheduleStatus, assert_uses_token,
    code_scope_of_schedule,
};
use crate::modules::exam_schedules::repo;
use crate::shared::access_code::derive_access_code;
use crate::state::ExamState;

use super::assert_manageable_schedule;

fn derive_for(state: &ExamState, schedule: &ExamSchedule) -> AccessCodeResult {
    let scope = code_scope_of_schedule(schedule, Timestamp::now());
    let derived = derive_access_code(
        &state.access_code_secret,
        &scope.scope,
        scope.rotation,
        scope.at,
    );
    AccessCodeResult {
        access_code: derived.code,
        rotation: scope.rotation,
        expires_at: derived.expires_at,
        slot_index: derived.slot_index,
    }
}

pub(crate) async fn get_access_code(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<AccessCodeResult, AppError> {
    let found = assert_manageable_schedule(state, user, id).await?;
    if found.status != ExamScheduleStatus::Scheduled {
        return Err(AppError::conflict("SCHEDULE_CANCELLED"));
    }
    assert_uses_token(found.delivery_mode, found.package_id)?;
    Ok(derive_for(state, &found))
}

pub(crate) async fn rotate_access_code(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<AccessCodeResult, AppError> {
    let found = assert_manageable_schedule(state, user, id).await?;
    assert_uses_token(found.delivery_mode, found.package_id)?;
    let rotated = repo::write::rotate_token(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::conflict("SCHEDULE_CANCELLED"))?;
    Ok(derive_for(state, &rotated))
}
