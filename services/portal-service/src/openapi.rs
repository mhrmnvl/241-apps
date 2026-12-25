use platform_core::openapi::document;
use utoipa::OpenApi;

use crate::shared::error::FileUsageReference;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Portal Service API"),
    components(schemas(FileUsageReference,))
)]
pub struct PortalOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = PortalOpenApi::openapi();
    crate::modules::merge_openapi(&mut doc);
    document(doc, env!("CARGO_PKG_VERSION"))
}
