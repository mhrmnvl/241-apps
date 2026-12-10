mod handlers;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::question_imports::dtos::{
    ImportCountsDto, ImportErrorDto, ImportPointsDto, ImportPreviewDto, ImportPreviewForm,
    ImportQuestionsForm, ImportResultDto, SheetIdentityDto, TemplateFormatParam,
    TemplateLayoutParam,
};
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_download_template,
        handlers::handle_import_questions,
        handlers::handle_preview_import
    ),
    components(schemas(
        TemplateFormatParam,
        TemplateLayoutParam,
        ImportQuestionsForm,
        ImportPreviewForm,
        ImportErrorDto,
        ImportResultDto,
        SheetIdentityDto,
        ImportCountsDto,
        ImportPointsDto,
        ImportPreviewDto
    ))
)]
pub struct QuestionImportsApi;

pub fn bulk_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-imports/template",
        get(handlers::handle_download_template),
    )
}

pub fn router() -> Router<ExamState> {
    bulk_router()
}

pub fn upload_router() -> Router<ExamState> {
    Router::new()
        .route("/exam-imports", post(handlers::handle_import_questions))
        .route(
            "/exam-imports/preview",
            post(handlers::handle_preview_import),
        )
}
