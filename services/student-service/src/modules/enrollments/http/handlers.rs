use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    BulkCreateEnrollmentInput, BulkCreateResultDto, CreateEnrollmentInput, EnrollmentDto,
    ListEnrollmentsFilter, UpdateEnrollmentInput,
};
use crate::modules::enrollments::http::dto::ListEnrollmentsQuery;
use crate::modules::enrollments::use_cases::{bulk_create, create, delete, get, list, update};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/student-enrollments",
    tag = "Enrollments",
    params(ListEnrollmentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<EnrollmentDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_enrollments(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ListEnrollmentsQuery>,
) -> Result<PaginatedResponse<EnrollmentDto>, AppError> {
    assert_permissions(&user, &["enrollments.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ListEnrollmentsFilter {
        student_id: query.student_id,
        classroom_id: query.classroom_id,
        semester_id: query.semester_id,
        academic_year_id: query.academic_year_id,
        status: query.status,
    };
    let result = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        result.items,
        result.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/student-enrollments/{id}",
    tag = "Enrollments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EnrollmentDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_enrollment(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EnrollmentDto>, AppError> {
    assert_permissions(&user, &["enrollments.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/student-enrollments",
    tag = "Enrollments",
    request_body = CreateEnrollmentInput,
    responses(
        (status = 201, body = ApiResponse<EnrollmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_enrollment(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<CreateEnrollmentInput>,
) -> Result<ApiResponse<EnrollmentDto>, AppError> {
    assert_permissions(&user, &["enrollments.create"])?;
    Ok(ApiResponse::created(create::execute(&state, input).await?))
}

#[utoipa::path(
    post,
    path = "/student-enrollments/bulk",
    tag = "Enrollments",
    request_body = BulkCreateEnrollmentInput,
    responses(
        (status = 201, body = ApiResponse<BulkCreateResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_create_enrollments(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<BulkCreateEnrollmentInput>,
) -> Result<ApiResponse<BulkCreateResultDto>, AppError> {
    assert_permissions(&user, &["enrollments.create"])?;
    Ok(ApiResponse::created(
        bulk_create::execute(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/student-enrollments/{id}",
    tag = "Enrollments",
    params(("id" = Uuid, Path)),
    request_body = UpdateEnrollmentInput,
    responses(
        (status = 200, body = ApiResponse<EnrollmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_enrollment(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEnrollmentInput>,
) -> Result<ApiResponse<EnrollmentDto>, AppError> {
    assert_permissions(&user, &["enrollments.update"])?;
    Ok(ApiResponse::ok(update::execute(&state, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/student-enrollments/{id}",
    tag = "Enrollments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Enrollment berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_enrollment(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["enrollments.delete"])?;
    delete::execute(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
