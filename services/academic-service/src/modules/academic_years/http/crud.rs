use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListAcademicYearsQuery;
use crate::modules::academic_years::domain::{
    AcademicYearDto, CreateAcademicYearInput, UpdateAcademicYearInput,
};
use crate::modules::academic_years::use_cases::{crud, lifecycle};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/academic-years",
    tag = "Academic Years",
    params(ListAcademicYearsQuery),
    responses(
        (status = 200, body = PaginatedResponse<AcademicYearDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_academic_years(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListAcademicYearsQuery>,
) -> Result<PaginatedResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let res = crud::list_paged(&state.pool, query.search.as_deref(), page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/academic-years/{id}",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AcademicYearDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.read"])?;
    Ok(ApiResponse::ok(crud::get_by_id(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/academic-years",
    tag = "Academic Years",
    request_body = CreateAcademicYearInput,
    responses(
        (status = 201, body = ApiResponse<AcademicYearDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateAcademicYearInput>,
) -> Result<ApiResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.create"])?;
    Ok(ApiResponse::created(
        crud::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/academic-years/{id}",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    request_body = UpdateAcademicYearInput,
    responses(
        (status = 200, body = ApiResponse<AcademicYearDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateAcademicYearInput>,
) -> Result<ApiResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.update"])?;
    Ok(ApiResponse::ok(crud::update(&state.pool, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/academic-years/{id}",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Academic year deleted"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-years.delete"])?;
    lifecycle::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
