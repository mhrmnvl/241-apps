mod activities;
mod bulk;
mod mutations;
mod presets;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::exam_activities::domain::{
    ActivityStatus, ActivityTokenMode, ExamDeliveryMode, ExamOfflineKind, ReadinessKey,
};
use crate::modules::exam_activities::dtos::{
    ActivityReadinessCheckDto, ActivityReadinessDto, AssignActivityClassroomsRequest,
    AttachActivityPackageRequest, CreateActivityRequest, ExamActivityDetailDto, ExamActivityDto,
    ExamActivityScheduleDto, ExamPolicyPresetDto, IssueParticipantNumbersResponseDto,
    UpdateActivityAutoStatusRequest, UpdateActivityPolicyRequest, UpdateActivityStatusRequest,
};
use crate::shared::policy::{ExamCategory, ExamPolicy, ExamType};
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        activities::handle_list_activities,
        activities::handle_create_activity,
        bulk::handle_readiness_of_day,
        activities::handle_get_activity,
        mutations::handle_update_status,
        mutations::handle_update_auto_status,
        activities::handle_assign_classrooms,
        activities::handle_attach_package,
        bulk::handle_issue_participant_numbers,
        mutations::handle_update_policy,
        mutations::handle_rotate_token,
        presets::handle_list_presets,
        presets::handle_update_preset
    ),
    components(schemas(
        ExamType,
        ExamCategory,
        ExamPolicy,
        ActivityStatus,
        ActivityTokenMode,
        ExamDeliveryMode,
        ExamOfflineKind,
        ReadinessKey,
        CreateActivityRequest,
        AssignActivityClassroomsRequest,
        AttachActivityPackageRequest,
        UpdateActivityStatusRequest,
        UpdateActivityAutoStatusRequest,
        UpdateActivityPolicyRequest,
        ExamActivityDto,
        ExamActivityScheduleDto,
        ExamActivityDetailDto,
        ActivityReadinessCheckDto,
        ActivityReadinessDto,
        IssueParticipantNumbersResponseDto,
        ExamPolicyPresetDto
    ))
)]
pub struct ExamActivitiesApi;

pub fn router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-activities",
            get(activities::handle_list_activities).post(activities::handle_create_activity),
        )
        .route(
            "/exam-activities/{id}",
            get(activities::handle_get_activity).patch(mutations::handle_update_status),
        )
        .route(
            "/exam-activities/{id}/auto-status",
            patch(mutations::handle_update_auto_status),
        )
        .route(
            "/exam-activities/{id}/classrooms",
            post(activities::handle_assign_classrooms),
        )
        .route(
            "/exam-activities/{id}/package",
            post(activities::handle_attach_package),
        )
        .route(
            "/exam-activities/{id}/policy",
            patch(mutations::handle_update_policy),
        )
        .route(
            "/exam-activities/{id}/token/rotate",
            post(mutations::handle_rotate_token),
        )
        .route("/exam-policy-presets", get(presets::handle_list_presets))
        .route(
            "/exam-policy-presets/{type}",
            patch(presets::handle_update_preset),
        )
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-activities/readiness",
            get(bulk::handle_readiness_of_day),
        )
        .route(
            "/exam-activities/{id}/participant-numbers/issue",
            post(bulk::handle_issue_participant_numbers),
        )
}
