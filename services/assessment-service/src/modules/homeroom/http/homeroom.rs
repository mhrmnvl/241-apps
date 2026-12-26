use axum::Json;
use axum::extract::{Path, Query, State};
use serde_json::json;
use service_kit::access_control::assert_permissions;
use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::clients::academic_lookup::SupervisedClassroom;
use crate::modules::homeroom::dto::{
    HomeroomClassroomsQuery, HomeroomDataDto, HomeroomSemesterQuery, LedgerDto,
    SaveHomeroomDataRequest, SaveHomeroomDataResponse,
};
use crate::modules::homeroom::dtos_final::{ClassroomLockResultDto, ClassroomUnlockResultDto};
use crate::modules::homeroom::use_cases::{classrooms, homeroom_data, homeroom_save, ledger};
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/homeroom/classrooms",
    operation_id = "handle_list_homeroom_classrooms",
    tag = "Homeroom",
    params(HomeroomClassroomsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<SupervisedClassroom>>),
        (status = 404)
    )
)]
pub(crate) async fn handle_classrooms(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<HomeroomClassroomsQuery>,
) -> Result<ApiResponse<Vec<SupervisedClassroom>>, AppError> {
    assert_permissions(&user, &["homeroom-records.read"])?;
    Ok(ApiResponse::ok(
        classrooms::list_homeroom_classrooms(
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
    path = "/homeroom/classrooms/{classroomId}/data",
    tag = "Homeroom",
    params(("classroomId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<HomeroomDataDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_data(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<HomeroomDataDto>, AppError> {
    assert_permissions(&user, &["homeroom-records.read"])?;
    Ok(ApiResponse::ok(
        homeroom_data::get_homeroom_data(&state, &user, classroom_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/homeroom/classrooms/{classroomId}/data",
    tag = "Homeroom",
    params(("classroomId" = Uuid, Path), HomeroomSemesterQuery),
    request_body = SaveHomeroomDataRequest,
    responses(
        (status = 200, body = ApiResponse<SaveHomeroomDataResponse>),
        (status = 404)
    )
)]
pub(crate) async fn handle_save_data(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<HomeroomSemesterQuery>,
    Json(body): Json<SaveHomeroomDataRequest>,
) -> Result<ApiResponse<SaveHomeroomDataResponse>, AppError> {
    assert_permissions(&user, &["homeroom-records.manage"])?;
    Ok(ApiResponse::ok(
        homeroom_save::save_homeroom_data(
            &state,
            &user,
            classroom_id,
            query.semester_id,
            body.students,
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/homeroom/classrooms/{classroomId}/ledger",
    tag = "Homeroom",
    params(("classroomId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<LedgerDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_ledger(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<LedgerDto>, AppError> {
    assert_permissions(&user, &["homeroom-records.read"])?;
    Ok(ApiResponse::ok(
        ledger::get_ledger(&state, &user, classroom_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/homeroom/classrooms/{classroomId}/lock",
    tag = "Homeroom",
    params(("classroomId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<ClassroomLockResultDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_lock(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<ClassroomLockResultDto>, AppError> {
    assert_permissions(&user, &["homeroom-records.manage"])?;
    let semester_id = query.semester_id;
    let result = homeroom_save::lock_classroom(&state, &user, classroom_id, semester_id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "homeroom-records.lock",
        Some(classroom_id.to_string()),
        Some(json!({ "semesterId": semester_id })),
    )
    .await;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/homeroom/classrooms/{classroomId}/unlock",
    tag = "Homeroom",
    params(("classroomId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<ClassroomUnlockResultDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_unlock(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<ClassroomUnlockResultDto>, AppError> {
    assert_permissions(&user, &["homeroom-records.manage"])?;
    let semester_id = query.semester_id;
    let result = homeroom_save::unlock_classroom(&state, &user, classroom_id, semester_id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "homeroom-records.unlock",
        Some(classroom_id.to_string()),
        Some(json!({ "semesterId": semester_id })),
    )
    .await;
    Ok(ApiResponse::ok(result))
}
