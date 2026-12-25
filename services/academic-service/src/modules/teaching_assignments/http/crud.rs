use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::patch::PatchBody;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde_json::json;
use uuid::Uuid;

use super::dto::{ListMyTeachingAssignmentsQuery, ListTeachingAssignmentsQuery};
use crate::modules::teaching_assignments::domain::{
    CreateTeachingAssignmentInput, CreateTeachingAssignmentsResultDto, TeachingAssignmentDto,
    TeachingAssignmentListFilter, UpdateTeachingAssignmentInput,
};
use crate::modules::teaching_assignments::use_cases::crud;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/teaching-assignments",
    tag = "Teaching Assignments",
    params(ListTeachingAssignmentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<TeachingAssignmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_teaching_assignments(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListTeachingAssignmentsQuery>,
) -> Result<PaginatedResponse<TeachingAssignmentDto>, AppError> {
    assert_permissions(&user, &["teaching-assignments.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = TeachingAssignmentListFilter {
        employee_id: query.employee_id,
        classroom_id: query.classroom_id,
        subject_id: query.subject_id,
        semester_id: query.semester_id,
    };
    let res = crud::list_paged(&state, &filter, query.search.as_deref(), page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/me",
    tag = "Teaching Assignments",
    params(ListMyTeachingAssignmentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<TeachingAssignmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_my_teaching_assignments(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListMyTeachingAssignmentsQuery>,
) -> Result<PaginatedResponse<TeachingAssignmentDto>, AppError> {
    assert_permissions(&user, &["teaching-assignments.read-own"])?;
    let user_id = user.user_uuid()?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = TeachingAssignmentListFilter {
        employee_id: None,
        classroom_id: query.classroom_id,
        subject_id: query.subject_id,
        semester_id: query.semester_id,
    };
    let res = crud::list_mine(&state, user_id, filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/{id}",
    tag = "Teaching Assignments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<TeachingAssignmentDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_teaching_assignment(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<TeachingAssignmentDto>, AppError> {
    assert_permissions(&user, &["teaching-assignments.read"])?;
    Ok(ApiResponse::ok(crud::get_by_id(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/teaching-assignments",
    tag = "Teaching Assignments",
    request_body = CreateTeachingAssignmentInput,
    responses(
        (status = 201, body = ApiResponse<CreateTeachingAssignmentsResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_teaching_assignment(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateTeachingAssignmentInput>,
) -> Result<ApiResponse<CreateTeachingAssignmentsResultDto>, AppError> {
    assert_permissions(&user, &["teaching-assignments.create"])?;
    let result = crud::create(&state, input).await?;
    let ids: Vec<_> = result.created.iter().map(|row| row.id).collect();
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "teaching-assignments.create",
        None,
        Some(json!({ "count": ids.len(), "ids": ids })),
    )
    .await;
    Ok(ApiResponse::created(result))
}

#[utoipa::path(
    patch,
    path = "/teaching-assignments/{id}",
    tag = "Teaching Assignments",
    params(("id" = Uuid, Path)),
    request_body = UpdateTeachingAssignmentInput,
    responses(
        (status = 200, body = ApiResponse<TeachingAssignmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_teaching_assignment(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    body: PatchBody<UpdateTeachingAssignmentInput>,
) -> Result<ApiResponse<TeachingAssignmentDto>, AppError> {
    assert_permissions(&user, &["teaching-assignments.update"])?;
    let updated = crud::update(&state, id, body.input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "teaching-assignments.update",
        Some(id.to_string()),
        Some(json!({ "fields": body.fields })),
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/teaching-assignments/{id}",
    tag = "Teaching Assignments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Teaching assignment deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_teaching_assignment(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["teaching-assignments.delete"])?;
    crud::delete(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "teaching-assignments.delete",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
