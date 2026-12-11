use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;

use crate::shared::error::{
    CategoryInUseConflictEnvelope, FileInUseConflictEnvelope, FileUsageReference,
    UnprocessableEnvelope,
};

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse),
        (status = 503, description = "Database unavailable", body = HealthResponse)
    )
)]
#[expect(
    dead_code,
    reason = "OpenAPI path declaration for platform_core::health::health_router"
)]
fn handle_health() {}

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Portal Service API"),
    paths(handle_health),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        UnprocessableEnvelope,
        FileInUseConflictEnvelope,
        CategoryInUseConflictEnvelope,
        FileUsageReference,
    ))
)]
pub struct PortalOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = PortalOpenApi::openapi();
    crate::modules::merge_openapi(&mut doc);
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
