use chrono::{DateTime, Utc};
use serde_json::json;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{
    ActivitySessionCloser, ActivityStatus, AdvanceDecision, AdvanceResult, AutoStatusReason,
    ExamActivity, ExamDeliveryMode, NoopActivitySessionCloser, SYSTEM_ACTOR_ID, decide_advance,
};
use crate::modules::exam_activities::repo;
use crate::modules::exam_packages::ExamPackageStatus;
use crate::state::ExamState;

use super::audit_activity_mirror;

async fn is_package_ready(state: &ExamState, activity: &ExamActivity) -> Result<bool, ExamError> {
    let Some(package_id) = activity.package_id else {
        return Ok(false);
    };
    let status = repo::read::find_package_status(&state.pool, package_id).await?;
    Ok(matches!(
        status,
        Some(ExamPackageStatus::Approved | ExamPackageStatus::Locked)
    ))
}

async fn try_open(
    state: &ExamState,
    activity: &ExamActivity,
    result: &mut AdvanceResult,
) -> Result<(), ExamError> {
    if !is_package_ready(state, activity).await? {
        result.blocked.push(activity.id);
        return Ok(());
    }
    let changed = repo::advance::update_status_if(
        &state.pool,
        activity.id,
        ActivityStatus::Scheduled,
        ActivityStatus::Active,
        SYSTEM_ACTOR_ID,
        AutoStatusReason::AutoOpen,
    )
    .await?;
    if changed {
        result.opened.push(activity.id);
        audit_activity_mirror(
            state,
            None,
            "exam.activity.status_change",
            activity.id,
            json!({
                "activityId": activity.id,
                "action": AutoStatusReason::AutoOpen.as_str(),
                "before": ActivityStatus::Scheduled,
                "after": ActivityStatus::Active
            }),
        )
        .await;
    }
    Ok(())
}

async fn try_close(
    state: &ExamState,
    activity: &ExamActivity,
    closer: &dyn ActivitySessionCloser,
    result: &mut AdvanceResult,
) -> Result<(), ExamError> {
    let active_online = activity.status == ActivityStatus::Active
        && activity.delivery_mode == ExamDeliveryMode::Online;
    if active_online
        && repo::advance::has_regular_in_progress_sessions(&state.pool, activity.id).await?
    {
        return Ok(());
    }
    let changed = repo::advance::update_status_if(
        &state.pool,
        activity.id,
        activity.status,
        ActivityStatus::Closed,
        SYSTEM_ACTOR_ID,
        AutoStatusReason::AutoClose,
    )
    .await?;
    if !changed {
        return Ok(());
    }
    result.closed.push(activity.id);
    audit_activity_mirror(
        state,
        None,
        "exam.activity.status_change",
        activity.id,
        json!({
            "activityId": activity.id,
            "action": AutoStatusReason::AutoClose.as_str(),
            "before": activity.status,
            "after": ActivityStatus::Closed
        }),
    )
    .await;
    if active_online {
        closer
            .close_activity_sessions(activity.id, SYSTEM_ACTOR_ID)
            .await?;
    }
    Ok(())
}

pub async fn advance_activity_statuses_with_closer(
    state: &ExamState,
    now: DateTime<Utc>,
    closer: &dyn ActivitySessionCloser,
) -> Result<AdvanceResult, ExamError> {
    let due = repo::advance::find_due_for_advance(&state.pool, now).await?;
    let mut result = AdvanceResult::default();
    for activity in &due {
        let outcome = match decide_advance(activity, now) {
            AdvanceDecision::Noop => Ok(()),
            AdvanceDecision::TryAutoOpen => try_open(state, activity, &mut result).await,
            AdvanceDecision::AutoClose => try_close(state, activity, closer, &mut result).await,
        };
        if let Err(err) = outcome {
            tracing::error!(
                activity_id = %activity.id,
                error = %err,
                "Gagal memajukan status kegiatan"
            );
        }
    }
    Ok(result)
}

pub async fn advance_activity_statuses(
    state: &ExamState,
    now: DateTime<Utc>,
) -> Result<AdvanceResult, ExamError> {
    advance_activity_statuses_with_closer(state, now, &NoopActivitySessionCloser).await
}
