use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::{validate_create_activity, validate_save_scores, validate_update_activity};
use super::dtos::{
    CocurricularDetailDto, CocurricularLevelInput, CreateCocurricularActivityRequest,
    UpdateCocurricularActivityRequest,
};
use super::repo::{self, ActivityRow};
use super::repo_activities;
use super::use_cases::{Access, access_of, build_detail};
use crate::shared::classroom_lock::{ensure_classroom_unlocked, ensure_enrollments_unlocked};
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

fn denied() -> AppError {
    AppError::forbidden("Hanya guru yang ditugaskan di kelas ini yang dapat mengisi kokurikuler")
}

async fn find_activity(state: &AssessmentState, id: Uuid) -> Result<ActivityRow, AppError> {
    repo::find_active_activity(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Kegiatan tidak ditemukan"))
}

async fn assert_can_edit(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    activity: &ActivityRow,
) -> Result<Access, AppError> {
    let access = access_of(state, user, activity.classroom_id, activity.semester_id).await?;
    if !access.can_manage {
        return Err(denied());
    }
    let caller_id = user.user_uuid()?;
    if !access.manage_all && activity.created_by_user_id != caller_id {
        return Err(AppError::forbidden(
            "Hanya pembuat kegiatan yang dapat mengubah atau menghapusnya",
        ));
    }
    Ok(access)
}

pub(crate) async fn create_activity(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    req: CreateCocurricularActivityRequest,
) -> Result<CocurricularDetailDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let (dimension, description) = validate_create_activity(req)?;
    let access = access_of(state, user, classroom_id, semester.id).await?;
    if !access.can_manage {
        return Err(denied());
    }
    ensure_classroom_unlocked(state, classroom_id, semester.id).await?;
    let caller_id = user.user_uuid()?;
    repo_activities::insert_activity(
        &state.pool,
        classroom_id,
        semester.id,
        &dimension,
        &description,
        caller_id,
    )
    .await?;
    build_detail(state, user, access, classroom_id, semester.id, None).await
}

pub(crate) async fn update_activity(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
    req: UpdateCocurricularActivityRequest,
) -> Result<CocurricularDetailDto, AppError> {
    let activity = find_activity(state, id).await?;
    let access = assert_can_edit(state, user, &activity).await?;
    ensure_classroom_unlocked(state, activity.classroom_id, activity.semester_id).await?;
    let (dimension, description) = validate_update_activity(req)?;
    repo_activities::update_activity(
        &state.pool,
        activity.id,
        dimension.as_deref(),
        description.as_deref(),
    )
    .await?;
    build_detail(
        state,
        user,
        access,
        activity.classroom_id,
        activity.semester_id,
        None,
    )
    .await
}

pub(crate) async fn delete_activity(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<CocurricularDetailDto, AppError> {
    let activity = find_activity(state, id).await?;
    let access = assert_can_edit(state, user, &activity).await?;
    ensure_classroom_unlocked(state, activity.classroom_id, activity.semester_id).await?;
    repo_activities::soft_delete_activity(&state.pool, activity.id).await?;
    build_detail(
        state,
        user,
        access,
        activity.classroom_id,
        activity.semester_id,
        None,
    )
    .await
}

pub(crate) async fn save_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
    inputs: Vec<CocurricularLevelInput>,
) -> Result<CocurricularDetailDto, AppError> {
    let activity = find_activity(state, id).await?;
    let access = access_of(state, user, activity.classroom_id, activity.semester_id).await?;
    if !access.can_manage {
        return Err(denied());
    }
    let enrollments = state
        .enrollments
        .list_by_classroom(
            activity.classroom_id,
            Some(activity.semester_id),
            Some(2_000),
        )
        .await?;
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    ensure_enrollments_unlocked(state, &enrollment_ids).await?;
    let members: HashSet<Uuid> = enrollment_ids.into_iter().collect();
    validate_save_scores(&inputs, &members)?;
    repo_activities::save_scores_tx(&state.pool, activity.id, &inputs).await?;
    build_detail(
        state,
        user,
        access,
        activity.classroom_id,
        activity.semester_id,
        Some(enrollments),
    )
    .await
}

pub(crate) async fn submit_activity(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<CocurricularDetailDto, AppError> {
    let activity = find_activity(state, id).await?;
    let access = access_of(state, user, activity.classroom_id, activity.semester_id).await?;
    if !access.can_manage {
        return Err(denied());
    }
    ensure_classroom_unlocked(state, activity.classroom_id, activity.semester_id).await?;
    let caller_id = user.user_uuid()?;
    repo_activities::submit_activity_tx(&state.pool, activity.id, caller_id).await?;
    build_detail(
        state,
        user,
        access,
        activity.classroom_id,
        activity.semester_id,
        None,
    )
    .await
}

pub(crate) async fn submit_classroom(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<CocurricularDetailDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let access = access_of(state, user, classroom_id, semester.id).await?;
    if !access.can_manage {
        return Err(denied());
    }
    ensure_classroom_unlocked(state, classroom_id, semester.id).await?;
    let caller_id = user.user_uuid()?;
    repo_activities::submit_classroom_tx(&state.pool, classroom_id, semester.id, caller_id).await?;
    build_detail(state, user, access, classroom_id, semester.id, None).await
}
