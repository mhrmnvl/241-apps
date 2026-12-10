use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::dtos::{
    AddPackageQuestionRequest, ExamPackageDetailDto, ReorderPackageQuestionsRequest,
    TakePackageQuestionsRequest, UpdatePackageQuestionRequest,
};
use crate::modules::exam_packages::use_cases;
use crate::modules::questions::QuestionDetailDto;
use crate::state::ExamState;

#[utoipa::path(
    get,
    path = "/exam-packages/{id}/questions/{questionId}",
    tag = "Exam Packages",
    summary = "Get a question of a package with its current version",
    params(("id" = Uuid, Path), ("questionId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<QuestionDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_package_question(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((id, question_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<QuestionDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.read"])?;
    let question = use_cases::get_package_question(&state, &user, id, question_id).await?;
    Ok(ApiResponse::ok(QuestionDetailDto::from(question)))
}

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/questions",
    tag = "Exam Packages",
    summary = "Write a new question inside a package",
    params(("id" = Uuid, Path)),
    request_body = AddPackageQuestionRequest,
    responses(
        (status = 201, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_add_package_question(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<AddPackageQuestionRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::add_question(&state, &user, id, req).await?;
    Ok(ApiResponse::created(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/questions/take",
    tag = "Exam Packages",
    summary = "Copy questions from an approved or scheduled package",
    params(("id" = Uuid, Path)),
    request_body = TakePackageQuestionsRequest,
    responses(
        (status = 201, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_take_package_questions(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<TakePackageQuestionsRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::take_questions(&state, &user, id, req).await?;
    Ok(ApiResponse::created(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    put,
    path = "/exam-packages/{id}/questions/order",
    tag = "Exam Packages",
    summary = "Put the questions of a package in a new order",
    params(("id" = Uuid, Path)),
    request_body = ReorderPackageQuestionsRequest,
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reorder_package_questions(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ReorderPackageQuestionsRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::reorder_questions(&state, &user, id, req).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    patch,
    path = "/exam-packages/{id}/questions/{questionId}",
    tag = "Exam Packages",
    summary = "Change a question of a package",
    params(("id" = Uuid, Path), ("questionId" = Uuid, Path)),
    request_body = UpdatePackageQuestionRequest,
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_package_question(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((id, question_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdatePackageQuestionRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::update_question(&state, &user, id, question_id, req).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    delete,
    path = "/exam-packages/{id}/questions/{questionId}",
    tag = "Exam Packages",
    summary = "Remove a question from a package",
    params(("id" = Uuid, Path), ("questionId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_remove_package_question(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((id, question_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::remove_question(&state, &user, id, question_id).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}
