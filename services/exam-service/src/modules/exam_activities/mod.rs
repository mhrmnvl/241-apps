pub mod domain;
pub mod dtos;
mod http;
mod repo;
mod use_cases;

pub use domain::advance::{
    ActivitySessionCloser, AdvanceDecision, AdvanceResult, NoopActivitySessionCloser,
    decide_advance,
};
pub use domain::rules::{
    ActivityEventRef, ActivityRuleCheck, assert_activity_allowed, assert_event_type_change_allowed,
    assert_exam_event_type, assert_type_allowed, types_in_category,
};
pub use domain::validation::{
    CreateValidationInput, MAX_DURATION_MINUTES, assert_can_attach_package,
    assert_package_status_ready, assert_status_transition_allowed, parse_jakarta_day_range,
    validate_create_activity,
};
pub use domain::{
    ActivityDetail, ActivityDetailSchedule, ActivityReadiness, ActivityScheduleSummary,
    ActivityStatus, ActivityTokenMode, AutoStatusReason, ExamActivity, ExamDeliveryMode,
    ExamEventStatus, ExamOfflineKind, NamedActivity, NewExamActivity, PolicyPresetRecord,
    ReadinessCheck, ReadinessKey, SYSTEM_ACTOR_ID,
};
pub use dtos::{
    ActivityReadinessCheckDto, ActivityReadinessDto, ActivityReadinessQuery,
    AssignActivityClassroomsRequest, AttachActivityPackageRequest, CreateActivityRequest,
    ExamActivityDetailDto, ExamActivityDto, ExamActivityQuery, ExamActivityScheduleDto,
    ExamPolicyPresetDto, IssueParticipantNumbersResponseDto, UpdateActivityAutoStatusRequest,
    UpdateActivityPolicyRequest, UpdateActivityStatusRequest,
};
pub use http::{ExamActivitiesApi, bulk_router, router};
pub use use_cases::{
    advance_activity_statuses, advance_activity_statuses_with_closer, find_activities_by_ids,
    find_activity_by_id, update_activity_status_with_closer, update_status_if_cas,
    update_status_if_idle_cas,
};
