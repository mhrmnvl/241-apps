use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::{ClassroomContextQuery, SupervisedClassroomsQuery, SupervisesClassroomQuery};
use crate::modules::classrooms::domain::context::ClassroomContextDto;
use crate::modules::classrooms::domain::{
    ClassroomDetailDto, ClassroomSummaryDto, SupervisedClassroomDto, SupervisesClassroomDto,
};
use crate::modules::classrooms::use_cases::{context, internal};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/classrooms/supervised",
    tag = "Classrooms Internal",
    params(SupervisedClassroomsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SupervisedClassroomDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_supervised_classrooms(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<SupervisedClassroomsQuery>,
) -> Result<ApiResponse<Vec<SupervisedClassroomDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_supervised(&state.pool, query.employee_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/supervises",
    tag = "Classrooms Internal",
    params(SupervisesClassroomQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<SupervisesClassroomDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_check_supervises_classroom(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<SupervisesClassroomQuery>,
) -> Result<ApiResponse<SupervisesClassroomDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::supervises(
            &state.pool,
            query.employee_id,
            query.classroom_id,
            query.semester_id,
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/{id}/context",
    tag = "Classrooms Internal",
    params(("id" = Uuid, Path), ClassroomContextQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<ClassroomContextDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_classroom_context(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ClassroomContextQuery>,
) -> Result<ApiResponse<Option<ClassroomContextDto>>, AppError> {
    Ok(ApiResponse::ok(
        context::get_classroom_context(&state, id, query.semester_id, query.subject_limit).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/{id}/detail",
    tag = "Classrooms Internal",
    params(("id" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<ClassroomDetailDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_classroom_detail(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<ClassroomDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::find_detail_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/{id}/summary",
    tag = "Classrooms Internal",
    params(("id" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<ClassroomSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_classroom_summary(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<ClassroomSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::find_summary_by_id(&state.pool, id).await?,
    ))
}
