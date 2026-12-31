use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, put};
use axum::{Json, Router};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{
    SaveSubjectGroupRequest, SaveSubjectOrderRequest, SubjectGroupDto, SubjectOrderBlock,
};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_subject_groups,
        handle_create_subject_group,
        handle_rename_subject_group,
        handle_delete_subject_group,
        handle_save_subject_order,
    ),
    components(schemas(
        SubjectGroupDto,
        SaveSubjectGroupRequest,
        SaveSubjectOrderRequest,
        SubjectOrderBlock,
    ))
)]
pub(crate) struct SubjectGroupsApi;

pub(super) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/subject-groups",
            get(handle_list_subject_groups).post(handle_create_subject_group),
        )
        .route("/subject-groups/order", put(handle_save_subject_order))
        .route(
            "/subject-groups/{id}",
            patch(handle_rename_subject_group).delete(handle_delete_subject_group),
        )
}

#[utoipa::path(
    get,
    path = "/subject-groups",
    tag = "Subject Groups",
    responses((status = 200, body = ApiResponse<Vec<SubjectGroupDto>>))
)]
pub(super) async fn handle_list_subject_groups(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<SubjectGroupDto>>, AppError> {
    assert_permissions(&user, &["subjects.read"])?;
    Ok(ApiResponse::ok(use_cases::list(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/subject-groups",
    tag = "Subject Groups",
    request_body = SaveSubjectGroupRequest,
    responses(
        (status = 201, body = ApiResponse<SubjectGroupDto>),
        (status = 409)
    )
)]
pub(super) async fn handle_create_subject_group(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(request): Json<SaveSubjectGroupRequest>,
) -> Result<ApiResponse<SubjectGroupDto>, AppError> {
    assert_permissions(&user, &["subjects.update"])?;
    let group = use_cases::create(&state.pool, request).await?;
    Ok(ApiResponse::created(group))
}

#[utoipa::path(
    patch,
    path = "/subject-groups/{id}",
    tag = "Subject Groups",
    params(("id" = Uuid, Path)),
    request_body = SaveSubjectGroupRequest,
    responses(
        (status = 200, body = ApiResponse<SubjectGroupDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(super) async fn handle_rename_subject_group(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(request): Json<SaveSubjectGroupRequest>,
) -> Result<ApiResponse<SubjectGroupDto>, AppError> {
    assert_permissions(&user, &["subjects.update"])?;
    let group = use_cases::rename(&state.pool, id, request).await?;
    Ok(ApiResponse::ok(group))
}

#[utoipa::path(
    delete,
    path = "/subject-groups/{id}",
    tag = "Subject Groups",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Subject group deleted"),
        (status = 404),
        (status = 409)
    )
)]
pub(super) async fn handle_delete_subject_group(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["subjects.update"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/subject-groups/order",
    tag = "Subject Groups",
    request_body = SaveSubjectOrderRequest,
    responses(
        (status = 204, description = "Order of groups and subjects saved"),
        (status = 409)
    )
)]
pub(super) async fn handle_save_subject_order(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(request): Json<SaveSubjectOrderRequest>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["subjects.update"])?;
    use_cases::save_order(&state.pool, request).await?;
    Ok(StatusCode::NO_CONTENT)
}
