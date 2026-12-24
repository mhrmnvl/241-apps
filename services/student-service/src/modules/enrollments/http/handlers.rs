use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde_json::json;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    BulkCreateEnrollmentInput, BulkCreateResultDto, EnrollmentDto, EnrollmentIdsInput,
    ListEnrollmentsFilter,
};
use crate::modules::enrollments::http::dto::ListEnrollmentsQuery;
use crate::modules::enrollments::use_cases::{bulk_create, delete, get, list};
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
    .validated()?;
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
    path = "/student-enrollments/bulk",
    tag = "Enrollments",
    request_body = BulkCreateEnrollmentInput,
    responses(
        (status = 201, body = ApiResponse<BulkCreateResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_create_enrollments(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<BulkCreateEnrollmentInput>,
) -> Result<ApiResponse<BulkCreateResultDto>, AppError> {
    assert_permissions(&user, &["enrollments.create"])?;
    let student_ids: Vec<Uuid> = input.enrollments.iter().map(|row| row.student_id).collect();
    let result = bulk_create::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "enrollments.create",
        None,
        Some(json!({ "count": result.created, "studentIds": student_ids })),
    )
    .await;
    Ok(ApiResponse::created(result))
}

#[utoipa::path(
    delete,
    path = "/student-enrollments/bulk",
    tag = "Enrollments",
    request_body = EnrollmentIdsInput,
    responses(
        (status = 204, description = "Enrollments deleted"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_delete_enrollments(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<EnrollmentIdsInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["enrollments.delete"])?;
    delete::execute(&state, &input.ids).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "enrollments.delete",
        None,
        Some(json!({ "count": input.ids.len(), "ids": input.ids })),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
