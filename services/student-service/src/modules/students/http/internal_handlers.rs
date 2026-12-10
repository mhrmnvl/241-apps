use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::students::domain::update_inputs::InternalSearchFilter;
use crate::modules::students::domain::{
    StudentBiodataDto, StudentByUserDto, StudentDirectoryItemDto, StudentIdsInput,
    StudentInternalSearchItemDto, StudentPublicSummaryDto, StudentRefDto,
};
use crate::modules::students::http::dto::{
    parse_optional_clamped_limit, parse_optional_status, parse_optional_uuid,
};
use crate::modules::students::http::internal_dto::{DirectoryQuery, InternalSearchQuery};
use crate::modules::students::use_cases::{biodata, internal_reads, internal_search};
use crate::state::StudentState;

const INTERNAL_SEARCH_DEFAULT_LIMIT: usize = 50;
const INTERNAL_SEARCH_MIN_LIMIT: usize = 1;
const INTERNAL_SEARCH_MAX_LIMIT: usize = 200;

#[utoipa::path(
    get,
    path = "/students/internal/search",
    tag = "Students",
    params(InternalSearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentInternalSearchItemDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_internal_search(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Query(query): Query<InternalSearchQuery>,
) -> Result<ApiResponse<Vec<StudentInternalSearchItemDto>>, AppError> {
    let filter = InternalSearchFilter {
        search: query.search,
        status: parse_optional_status(query.status.as_deref())?,
        grade_id: parse_optional_uuid(query.grade_id.as_deref(), "gradeId")?,
        classroom_id: parse_optional_uuid(query.classroom_id.as_deref(), "classroomId")?,
        limit: parse_optional_clamped_limit(
            query.limit.as_deref(),
            INTERNAL_SEARCH_DEFAULT_LIMIT,
            INTERNAL_SEARCH_MIN_LIMIT,
            INTERNAL_SEARCH_MAX_LIMIT,
        )?,
    };
    Ok(ApiResponse::ok(
        internal_search::execute(&state, &filter).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/students/public-summary",
    tag = "Students",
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
    responses(
        (status = 200, body = ApiResponse<Vec<StudentRefDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_ids(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<StudentIdsInput>,
) -> Result<ApiResponse<Vec<StudentRefDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_reads::by_ids(&state, &input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/students/biodata/by-ids",
    tag = "Students",
    request_body = StudentIdsInput,
    responses(
        (status = 200, body = ApiResponse<Vec<StudentBiodataDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_biodata_by_ids(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<StudentIdsInput>,
) -> Result<ApiResponse<Vec<StudentBiodataDto>>, AppError> {
    Ok(ApiResponse::ok(biodata::execute(&state, &input).await?))
}

#[utoipa::path(
    get,
    path = "/students/by-user/{userId}",
    tag = "Students",
    params(("userId" = Uuid, Path)),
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
