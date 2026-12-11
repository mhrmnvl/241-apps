use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{
    ActivityRuleCheck, ActivityTokenMode, CreateValidationInput, ExamActivity, ExamDeliveryMode,
    NewExamActivity, assert_activity_allowed, assert_package_status_ready,
    validate_create_activity,
};
use crate::modules::exam_activities::dtos::CreateActivityRequest;
use crate::modules::exam_activities::repo;
use crate::shared::policy::{ExamPolicy, ExamType, default_policy, parse_policy};
use crate::shared::schedule_scope::ActivityScopeTarget;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::scope_for;

async fn assert_create_scope(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: &CreateActivityRequest,
) -> Result<(), ExamError> {
    let mut scope = scope_for(state, user)?;
    let target = ActivityScopeTarget {
        exam_type: req.exam_type,
        semester_id: req.semester_id,
        grade_id: req.grade_id,
        subject_id: req.subject_id,
        created_by_id: None,
        classroom_ids: None,
    };
    let rooms = (!req.classroom_ids.is_empty()).then_some(req.classroom_ids.as_slice());
    scope.assert_can_manage_activity(&target, rooms).await
}

async fn resolve_preset_policy(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: &CreateActivityRequest,
    offline: bool,
) -> Result<(Uuid, ExamPolicy), ExamError> {
    let preset_name: ExamType = req.preset_name.unwrap_or(req.exam_type);
    let event = match req.event_id {
        Some(eid) => repo::read::find_event_ref(&state.pool, eid).await?,
        None => None,
    };
    assert_activity_allowed(&ActivityRuleCheck {
        exam_type: req.exam_type,
        preset_name,
        token_mode: if offline {
            ActivityTokenMode::Rotating
        } else {
            req.token_mode
        },
        manage_all: has_permission(user, "exam-schedules.manage-all"),
        can_manage_events: has_permission(user, "exam-events.manage"),
        event: event.as_ref(),
        event_id: req.event_id,
        semester_id: req.semester_id,
        starts_at: req.starts_at,
        ends_at: req.ends_at,
    })?;
    let (preset_id, preset_val) = repo::presets::find_preset(&state.pool, preset_name)
        .await?
        .ok_or_else(|| ExamError::not_found("Preset kebijakan tidak ditemukan"))?;
    let policy = parse_policy(&preset_val, default_policy(preset_name))?;
    Ok((preset_id, policy))
}

fn build_new_activity(
    req: &CreateActivityRequest,
    actor_id: Uuid,
    preset_id: Uuid,
    policy: ExamPolicy,
    delivery_mode: ExamDeliveryMode,
    max_score: f64,
) -> NewExamActivity {
    let offline = delivery_mode == ExamDeliveryMode::Offline;
    NewExamActivity {
        semester_id: req.semester_id,
        event_id: req.event_id,
        grade_id: req.grade_id,
        subject_id: req.subject_id,
        package_id: req.package_id,
        exam_type: req.exam_type,
        token_mode: if offline {
            ActivityTokenMode::Static
        } else {
            req.token_mode
        },
        preset_id: Some(preset_id),
        policy,
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        duration_minutes: req.duration_minutes,
        delivery_mode,
        offline_kind: offline.then_some(req.offline_kind).flatten(),
        max_score,
        auto_status: req.auto_status.unwrap_or(true),
        created_by_id: actor_id,
    }
}

async fn validate_create_and_package(
    state: &ExamState,
    req: &CreateActivityRequest,
    delivery_mode: ExamDeliveryMode,
) -> Result<f64, ExamError> {
    let max_score = validate_create_activity(&CreateValidationInput {
        duration_minutes: req.duration_minutes,
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        delivery_mode,
        offline_kind: req.offline_kind,
        package_id: req.package_id,
        classroom_ids: &req.classroom_ids,
        max_score: req.max_score,
    })?;
    if let Some(pid) = req.package_id {
        assert_package_status_ready(repo::read::find_package_status(&state.pool, pid).await?)?;
    }
    Ok(max_score)
}

async fn issue_numbers_best_effort(state: &ExamState, semester_id: Uuid) {
    if let Err(err) = state.student.issue_participant_numbers(semester_id).await {
        tracing::warn!(
            semester_id = %semester_id,
            error = %err,
            "Participant numbers unavailable for semester"
        );
    }
}

pub(crate) async fn create_activity(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: CreateActivityRequest,
) -> Result<ExamActivity, ExamError> {
    assert_create_scope(state, user, &req).await?;
    let actor_id = user.user_uuid()?;
    let delivery_mode = req.delivery_mode.unwrap_or(ExamDeliveryMode::Online);
    let max_score = validate_create_and_package(state, &req, delivery_mode).await?;
    let (preset_id, policy) = resolve_preset_policy(
        state,
        user,
        &req,
        delivery_mode == ExamDeliveryMode::Offline,
    )
    .await?;
    let new_activity =
        build_new_activity(&req, actor_id, preset_id, policy, delivery_mode, max_score);
    let classrooms = if req.package_id.is_some() {
        req.classroom_ids.as_slice()
    } else {
        &[]
    };
    let created = repo::write::create(&state.pool, &new_activity, classrooms, actor_id).await?;
    issue_numbers_best_effort(state, req.semester_id).await;
    Ok(created)
}
