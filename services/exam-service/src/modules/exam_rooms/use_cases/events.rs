use std::collections::HashSet;

use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use uuid::Uuid;

use crate::modules::exam_activities::assert_exam_event_type;
use crate::modules::exam_rooms::domain::{ExamEvent, ExamEventEdit, NewExamEvent};
use crate::modules::exam_rooms::dtos::{
    CreateExamEventRequest, ExamEventQuery, UpdateExamEventRequest,
};
use crate::modules::exam_rooms::repo;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::{PERM_EVENTS_READ, PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE, PERM_TECHNICIAN};

pub(crate) struct PaginatedEvents {
    pub(crate) data: Vec<ExamEvent>,
    pub(crate) total: i64,
    pub(crate) page: i64,
    pub(crate) limit: i64,
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let len = name.chars().count();
    if len == 0 || len > 150 {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "examPeriodName")
            .with("min", 1)
            .with("max", 150));
    }
    Ok(())
}

fn validate_non_negative(value: i32, field: &str) -> Result<i32, AppError> {
    if value < 0 {
        return Err(AppError::bad_request("FIELD_NEGATIVE").with("field", field));
    }
    Ok(value)
}

async fn staffed_event_ids(
    state: &ExamState,
    user_id: Uuid,
    now: Timestamp,
    supervise: bool,
    technician: bool,
) -> Result<HashSet<Uuid>, AppError> {
    let mut allowed = HashSet::new();
    if supervise {
        for id in repo::events::list_event_ids_supervised_by(&state.pool, user_id, now).await? {
            allowed.insert(id);
        }
    }
    if technician {
        for id in repo::events::list_event_ids_by_technician(&state.pool, user_id).await? {
            allowed.insert(id);
        }
    }
    Ok(allowed)
}

fn reads_all_events_list(user: &AuthenticatedUser) -> bool {
    has_permission(user, PERM_EVENTS_READ)
        || has_permission(user, PERM_READ_ALL)
        || has_permission(user, PERM_MANAGE_ALL)
        || has_permission(user, "exam-grading.read")
        || has_permission(user, "exam-grading.read-all")
        || has_permission(user, "exam-grading.manage-all")
}

pub(crate) async fn list_events(
    state: &ExamState,
    user: &AuthenticatedUser,
    query: ExamEventQuery,
) -> Result<PaginatedEvents, AppError> {
    let NormalizedPagination { page, limit, .. } = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let allowed: Option<Vec<Uuid>> = if reads_all_events_list(user) {
        None
    } else {
        let uid = user.user_uuid()?;
        let ids = staffed_event_ids(
            state,
            uid,
            Timestamp::now(),
            has_permission(user, PERM_SUPERVISE),
            has_permission(user, PERM_TECHNICIAN),
        )
        .await?;
        Some(ids.into_iter().collect())
    };
    let (data, total) = repo::events::list_events(
        &state.pool,
        query.semester_id,
        query.status,
        allowed.as_deref(),
        page,
        limit,
    )
    .await?;
    Ok(PaginatedEvents {
        data,
        total,
        page,
        limit,
    })
}

pub(crate) async fn get_event_for_user(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamEvent, AppError> {
    let found = repo::events::find_event_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_EVENT_NOT_FOUND"))?;
    if has_permission(user, PERM_EVENTS_READ)
        || has_permission(user, PERM_READ_ALL)
        || has_permission(user, PERM_MANAGE_ALL)
    {
        return Ok(found);
    }
    let uid = user.user_uuid()?;
    let allowed = staffed_event_ids(
        state,
        uid,
        Timestamp::now(),
        has_permission(user, PERM_SUPERVISE),
        has_permission(user, PERM_TECHNICIAN),
    )
    .await?;
    if !allowed.contains(&id) {
        return Err(AppError::forbidden("EVENT_FORBIDDEN"));
    }
    Ok(found)
}

pub(crate) async fn create_event(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: CreateExamEventRequest,
) -> Result<ExamEvent, AppError> {
    validate_name(&req.name)?;
    assert_exam_event_type(req.exam_type)?;
    let late = validate_non_negative(
        req.late_tolerance_minutes.unwrap_or(30),
        "lateToleranceMinutes",
    )?;
    let min_sub = validate_non_negative(req.min_submit_minutes.unwrap_or(20), "minSubmitMinutes")?;
    let input = NewExamEvent {
        semester_id: req.semester_id,
        name: req.name,
        exam_type: req.exam_type,
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        late_tolerance_minutes: late,
        min_submit_minutes: min_sub,
        created_by_id: user.user_uuid()?,
    };
    repo::events::create_event(&state.pool, &input).await
}

pub(crate) async fn update_event(
    state: &ExamState,
    id: Uuid,
    req: UpdateExamEventRequest,
) -> Result<ExamEvent, AppError> {
    if let Some(ref name) = req.name {
        validate_name(name)?;
    }
    if let Some(exam_type) = req.exam_type {
        assert_exam_event_type(exam_type)?;
    }
    let late = req
        .late_tolerance_minutes
        .map(|v| validate_non_negative(v, "lateToleranceMinutes"))
        .transpose()?;
    let min_sub = req
        .min_submit_minutes
        .map(|v| validate_non_negative(v, "minSubmitMinutes"))
        .transpose()?;
    let edit = ExamEventEdit {
        name: req.name,
        exam_type: req.exam_type,
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        late_tolerance_minutes: late,
        min_submit_minutes: min_sub,
        status: req.status,
    };
    repo::events::update_event_checked(&state.pool, id, &edit).await
}
