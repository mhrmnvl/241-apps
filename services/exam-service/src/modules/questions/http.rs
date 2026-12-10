use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use utoipa::OpenApi;

use crate::error::ExamError;
use crate::modules::questions::content::{
    BooleanAnswer, Choice, ChoiceKey, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
    MultipleResponseContent, QuestionContent, QuestionType, ShortAnswerAnswer, ShortAnswerContent,
    SingleKeyAnswer, TrueFalseContent,
};
use crate::modules::questions::dtos::{
    QuestionDetailDto, QuestionScopeDto, QuestionVersionDto, ScopePairDto,
};
use crate::modules::questions::use_cases;
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_get_question_scope),
    components(schemas(
        QuestionType,
        ChoiceKey,
        Choice,
        SingleKeyAnswer,
        MultiKeyAnswer,
        BooleanAnswer,
        ShortAnswerAnswer,
        MultipleChoiceContent,
        MultipleResponseContent,
        TrueFalseContent,
        ShortAnswerContent,
        EssayContent,
        QuestionContent,
        QuestionVersionDto,
        QuestionDetailDto,
        ScopePairDto,
        QuestionScopeDto
    ))
)]
pub struct QuestionsApi;

pub fn router() -> Router<ExamState> {
    Router::new().route("/exam-questions/scope", get(handle_get_question_scope))
}

#[utoipa::path(
    get,
    path = "/exam-questions/scope",
    tag = "Exam Questions",
    summary = "Subjects and grades the signed-in user may use",
    responses(
        (status = 200, body = ApiResponse<QuestionScopeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_question_scope(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
) -> Result<ApiResponse<QuestionScopeDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.read"])?;
    let view = use_cases::get_question_scope(&state, &user).await?;
    Ok(ApiResponse::ok(QuestionScopeDto::from(view)))
}
