use platform_core::openapi::document;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(info(title = "241 Assessment Service API"))]
pub struct AssessmentOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = AssessmentOpenApi::openapi();
    crate::modules::merge_openapi(&mut doc);
    document(doc, env!("CARGO_PKG_VERSION"))
}
