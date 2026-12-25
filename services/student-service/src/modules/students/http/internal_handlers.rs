use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::students::domain::{
    StudentByUserDto, StudentDirectoryItemDto, StudentIdsInput, StudentPersonalDataDto,
    StudentPublicSummaryDto,
};
use crate::modules::students::http::dto::parse_optional_status;
use crate::modules::students::http::internal_dto::DirectoryQuery;
use crate::modules::students::use_cases::{internal_reads, personal_data};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/students/public-summary",
    tag = "Students",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<StudentPublicSummaryDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_public_summary(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
) -> Result<ApiResponse<StudentPublicSummaryDto>, AppError> {
    Ok(ApiResponse::ok(
        internal_reads::public_summary(&state).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/students/directory",
    tag = "Students",
    params(DirectoryQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentDirectoryItemDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_directory(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Query(query): Query<DirectoryQuery>,
) -> Result<ApiResponse<Vec<StudentDirectoryItemDto>>, AppError> {
    let status = parse_optional_status(query.status.as_deref())?;
    Ok(ApiResponse::ok(
        internal_reads::directory(&state, status).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/students/by-ids",
    tag = "Students",
    request_body = StudentIdsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentDirectoryItemDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_ids(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<StudentIdsInput>,
) -> Result<ApiResponse<Vec<StudentDirectoryItemDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_reads::by_ids(&state, &input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/students/personal-data/by-ids",
    tag = "Students",
    request_body = StudentIdsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentPersonalDataDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_personal_data_by_ids(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<StudentIdsInput>,
) -> Result<ApiResponse<Vec<StudentPersonalDataDto>>, AppError> {
    Ok(ApiResponse::ok(
        personal_data::execute(&state, &input).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/students/by-user/{userId}",
    tag = "Students",
    params(("userId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<StudentByUserDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_user(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<StudentByUserDto>, AppError> {
    Ok(ApiResponse::ok(
        internal_reads::by_user(&state, user_id).await?,
    ))
}
