use platform_core::openapi::document;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(info(title = "241 Exam Service API"))]
pub struct ExamOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = ExamOpenApi::openapi();
    crate::modules::merge_openapi(&mut doc);
    document(doc, env!("CARGO_PKG_VERSION"))
}
