use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{
    ActivitySessionCloser, ActivityStatus, ExamActivity, NoopActivitySessionCloser,
    assert_status_transition_allowed,
};
use crate::modules::exam_activities::dtos::UpdateActivityPolicyRequest;
use crate::modules::exam_activities::repo;
use crate::shared::policy::parse_policy;
use crate::state::ExamState;

use super::{audit_activity_mirror, scope_for, scope_target};

async fn assert_activity_manage_scope(
    state: &ExamState,
    user: &AuthenticatedUser,
    current: &ExamActivity,
) -> Result<(), ExamError> {
    let mut scope = scope_for(state, user)?;
    let classroom_ids = if scope.all_manage() {
        None
    } else {
        let rows = repo::read::list_schedules(&state.pool, current.id).await?;
        Some(rows.into_iter().map(|r| r.classroom_id).collect())
    };
    scope
        .assert_can_manage_activity(&scope_target(current, classroom_ids), None)
        .await
}

pub async fn update_activity_status_with_closer(
    state: &ExamState,
    user: &AuthenticatedUser,
    activity_id: Uuid,
    status: ActivityStatus,
    closer: &dyn ActivitySessionCloser,
) -> Result<ExamActivity, ExamError> {
    let current = repo::read::find_by_id(&state.pool, activity_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    assert_activity_manage_scope(state, user, &current).await?;
    assert_status_transition_allowed(current.delivery_mode, current.package_id, status)?;
    let actor_id = user.user_uuid()?;
    if current.status == ActivityStatus::Active && status != ActivityStatus::Active {
        closer
            .close_activity_sessions(activity_id, actor_id)
            .await?;
    }
    let (before_status, updated) =
        repo::mutations::update_status(&state.pool, activity_id, status, actor_id)
            .await?
            .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    audit_activity_mirror(
        state,
        Some(actor_id),
        "exam.activity.status_change",
        activity_id,
        json!({
            "activityId": activity_id,
            "action": "MANUAL",
            "before": before_status,
            "after": updated.status
        }),
    )
    .await;
    Ok(updated)
}

pub(crate) async fn update_activity_status(
    state: &ExamState,
    user: &AuthenticatedUser,
    activity_id: Uuid,
    status: ActivityStatus,
) -> Result<ExamActivity, ExamError> {
    update_activity_status_with_closer(state, user, activity_id, status, &NoopActivitySessionCloser)
        .await
}

pub(crate) async fn update_auto_status(
    state: &ExamState,
    user: &AuthenticatedUser,
    activity_id: Uuid,
    auto_status: bool,
) -> Result<ExamActivity, ExamError> {
    let current = repo::read::find_by_id(&state.pool, activity_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    assert_activity_manage_scope(state, user, &current).await?;
    let actor_id = user.user_uuid()?;
    repo::mutations::update_auto_status(&state.pool, activity_id, auto_status, actor_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))
}

pub(crate) async fn update_policy(
    state: &ExamState,
    actor_id: Uuid,
    activity_id: Uuid,
    req: UpdateActivityPolicyRequest,
) -> Result<ExamActivity, ExamError> {
    let current = repo::read::find_by_id(&state.pool, activity_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    if current.status == ActivityStatus::Active {
        return Err(ExamError::conflict(
            "ACTIVITY_ACTIVE",
            "Kebijakan kegiatan yang sedang berjalan tidak boleh diubah",
        ));
    }
    let patch_val = serde_json::to_value(&req).map_err(|e| ExamError::internal(e.to_string()))?;
    let next_policy = parse_policy(&patch_val, current.policy)?;
    let updated = repo::mutations::update_policy(&state.pool, activity_id, next_policy, actor_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    audit_activity_mirror(
        state,
        Some(actor_id),
        "exam.activity.policy_update",
        activity_id,
        json!({
            "activityId": activity_id,
            "action": "UPDATE_POLICY"
        }),
    )
    .await;
    Ok(updated)
}

pub(crate) async fn rotate_token(
    state: &ExamState,
    actor_id: Uuid,
    activity_id: Uuid,
) -> Result<ExamActivity, ExamError> {
    let updated = repo::mutations::rotate_token(&state.pool, activity_id, actor_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    audit_activity_mirror(
        state,
        Some(actor_id),
        "exam.activity.token_rotate",
        activity_id,
        json!({
            "activityId": activity_id,
            "action": "ROTATE_TOKEN",
            "tokenRotation": updated.token_rotation
        }),
    )
    .await;
    Ok(updated)
}
