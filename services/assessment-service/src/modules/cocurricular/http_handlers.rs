use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::domain::all_dimensions;
use super::dtos::{
    CocurricularClassroomDto, CocurricularClassroomsQuery, CocurricularDetailDto,
    CocurricularDimensionDto, CocurricularSemesterQuery, SetCocurricularTeachersRequest,
};
use super::{use_cases, use_cases_classrooms};
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/cocurricular-scores/dimensions",
    tag = "Cocurricular",
    responses(
        (status = 200, body = ApiResponse<Vec<CocurricularDimensionDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_dimensions(
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<CocurricularDimensionDto>>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.read"])?;
    Ok(ApiResponse::ok(all_dimensions()))
}

#[utoipa::path(
    get,
    path = "/cocurricular-scores/classrooms",
    operation_id = "handle_list_cocurricular_classrooms",
    tag = "Cocurricular",
    params(CocurricularClassroomsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<CocurricularClassroomDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_classrooms(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<CocurricularClassroomsQuery>,
) -> Result<ApiResponse<Vec<CocurricularClassroomDto>>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.read"])?;
    Ok(ApiResponse::ok(
        use_cases_classrooms::list_classrooms(
            &state,
            &user,
            query.semester_id,
            query.mine_only.unwrap_or(false),
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/cocurricular-scores/classrooms/{classroomId}",
    operation_id = "handle_cocurricular_classroom_detail",
    tag = "Cocurricular",
    params(("classroomId" = Uuid, Path), CocurricularSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<CocurricularDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_detail(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<CocurricularSemesterQuery>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_detail(&state, &user, classroom_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/cocurricular-scores/classrooms/{classroomId}/teachers",
    tag = "Cocurricular",
    params(("classroomId" = Uuid, Path), CocurricularSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_teachers(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<CocurricularSemesterQuery>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage-all"])?;
    Ok(ApiResponse::ok(
        use_cases_classrooms::list_teachers(&state, classroom_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/cocurricular-scores/classrooms/{classroomId}/teachers",
    tag = "Cocurricular",
    params(("classroomId" = Uuid, Path), CocurricularSemesterQuery),
    request_body = SetCocurricularTeachersRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_teachers(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<CocurricularSemesterQuery>,
    Json(body): Json<SetCocurricularTeachersRequest>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage-all"])?;
    Ok(ApiResponse::ok(
        use_cases_classrooms::set_teachers(
            &state,
            classroom_id,
            query.semester_id,
            body.employee_ids,
        )
        .await?,
    ))
}
