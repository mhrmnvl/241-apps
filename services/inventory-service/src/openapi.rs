use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Inventory Service API"),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
    ))
)]
pub struct InventoryOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = InventoryOpenApi::openapi();
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
