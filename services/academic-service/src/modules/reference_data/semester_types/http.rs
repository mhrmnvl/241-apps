use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::domain::{CreateSemesterTypeInput, SemesterTypeDto, UpdateSemesterTypeInput};
use super::use_cases;
use crate::state::AcademicState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListSemesterTypesQuery {
    pub search: Option<String>,
    pub is_active: Option<bool>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_semester_types,
        handle_get_semester_type,
        handle_create_semester_type,
        handle_update_semester_type,
        handle_delete_semester_type,
    ),
    components(schemas(SemesterTypeDto, CreateSemesterTypeInput, UpdateSemesterTypeInput,))
)]
pub(crate) struct SemesterTypesApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/semester-types",
            get(handle_list_semester_types).post(handle_create_semester_type),
        )
        .route(
            "/semester-types/{id}",
            get(handle_get_semester_type)
                .patch(handle_update_semester_type)
                .delete(handle_delete_semester_type),
        )
}

#[utoipa::path(
    get,
    path = "/semester-types",
    tag = "Semester Types",
    params(ListSemesterTypesQuery),
    responses(
        (status = 200, body = PaginatedResponse<SemesterTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semester_types(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListSemesterTypesQuery>,
) -> Result<PaginatedResponse<SemesterTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let res =
        use_cases::list_paged(&state.pool, query.search.as_deref(), query.is_active, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/semester-types/{id}",
    tag = "Semester Types",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SemesterTypeDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_semester_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SemesterTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/semester-types",
    tag = "Semester Types",
    request_body = CreateSemesterTypeInput,
    responses(
        (status = 201, body = ApiResponse<SemesterTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_semester_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateSemesterTypeInput>,
) -> Result<ApiResponse<SemesterTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.create"])?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/semester-types/{id}",
    tag = "Semester Types",
    params(("id" = Uuid, Path)),
    request_body = UpdateSemesterTypeInput,
    responses(
        (status = 200, body = ApiResponse<SemesterTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_semester_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSemesterTypeInput>,
) -> Result<ApiResponse<SemesterTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/semester-types/{id}",
    tag = "Semester Types",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Semester type deleted"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_semester_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-calendar-types.delete"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
