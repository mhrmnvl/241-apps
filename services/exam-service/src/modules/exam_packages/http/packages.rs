use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::exam_packages::dto::{
    CreateExamPackageRequest, ExamPackageDetailDto, ExamPackagePrintDto, ExamPackageQuery,
    ExamPackageSummaryDto, ExamPackageViewDto, RenameExamPackageRequest,
};
use crate::modules::exam_packages::use_cases;
use crate::state::ExamState;

#[utoipa::path(
    get,
    path = "/exam-packages",
    tag = "Exam Packages",
    summary = "List packages: your own in every status and the approved or locked ones of others",
    params(ExamPackageQuery),
    responses(
        (status = 200, body = PaginatedResponse<ExamPackageSummaryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_packages(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<ExamPackageQuery>,
) -> Result<PaginatedResponse<ExamPackageSummaryDto>, AppError> {
    assert_permissions(&user, &["exam-packages.read"])?;
    let page = use_cases::list_packages(&state, &user, query).await?;
    Ok(PaginatedResponse::new(
        page.data
            .into_iter()
            .map(ExamPackageSummaryDto::from)
            .collect(),
        page.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    post,
    path = "/exam-packages",
    tag = "Exam Packages",
    summary = "Create an empty draft package",
    request_body = CreateExamPackageRequest,
    responses(
        (status = 201, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(req): Json<CreateExamPackageRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, AppError> {
    assert_permissions(&user, &["exam-packages.create"])?;
    let created = use_cases::create_package(&state, &user, req).await?;
    Ok(ApiResponse::created(ExamPackageDetailDto::from(created)))
}

#[utoipa::path(
    get,
    path = "/exam-packages/{id}",
    tag = "Exam Packages",
    summary = "Get a package with its questions, their markers and the review history",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamPackageViewDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamPackageViewDto>, AppError> {
    assert_permissions(&user, &["exam-packages.read"])?;
    let view = use_cases::get_package(&state, &user, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(ExamPackageViewDto::from(view))).await)
}

#[utoipa::path(
    patch,
    path = "/exam-packages/{id}",
    tag = "Exam Packages",
    summary = "Rename a package",
    params(("id" = Uuid, Path)),
    request_body = RenameExamPackageRequest,
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rename_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RenameExamPackageRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, AppError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::rename_package(&state, &user, id, &req.title).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    delete,
    path = "/exam-packages/{id}",
    tag = "Exam Packages",
    summary = "Delete a package that is not waiting for review or scheduled",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["exam-packages.delete"])?;
    use_cases::delete_package(&state, &user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/exam-packages/{id}/print",
    tag = "Exam Packages",
    summary = "Get a package with full pinned questions and resolved keys for printing",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamPackagePrintDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_package_print(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamPackagePrintDto>, AppError> {
    assert_permissions(&user, &["exam-packages.read"])?;
    let view = use_cases::get_package_print(&state, &user, id).await?;
    Ok(ApiResponse::ok(ExamPackagePrintDto::from(view)))
}

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/copy",
    tag = "Exam Packages",
    summary = "Copy an approved or scheduled package into a new draft",
    params(("id" = Uuid, Path)),
    responses(
        (status = 201, body = ApiResponse<ExamPackageDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_copy_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamPackageDetailDto>, AppError> {
    assert_permissions(&user, &["exam-packages.create"])?;
    let created = use_cases::copy_package(&state, &user, id).await?;
    Ok(ApiResponse::created(ExamPackageDetailDto::from(created)))
}
