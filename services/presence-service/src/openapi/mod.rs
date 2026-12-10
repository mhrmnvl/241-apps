mod core_presence;
mod patterns_leave;
mod records_periods;

use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;
use utoipa::openapi::content::ContentBuilder;
use utoipa::openapi::path::{HttpMethod, OperationBuilder, PathItem, PathItemBuilder};
use utoipa::openapi::response::{ResponseBuilder, ResponsesBuilder};
use utoipa::openapi::schema::Ref;
use utoipa::openapi::{OpenApi as OpenApiDoc, RefOr};

use crate::shared::error::{
    IncompleteRecordDto, PeriodIncompleteEnvelope, PresenceUnprocessableEnvelope,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Presence Service API"),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        IncompleteRecordDto,
        PresenceUnprocessableEnvelope,
        PeriodIncompleteEnvelope,
    ))
)]
pub struct PresenceOpenApi;

fn health_response(description: &str) -> utoipa::openapi::response::Response {
    ResponseBuilder::new()
        .description(description)
        .content(
            "application/json",
            ContentBuilder::new()
                .schema(Some(RefOr::Ref(Ref::from_schema_name("HealthResponse"))))
                .build(),
        )
        .build()
}

fn health_path_item() -> PathItem {
    let op = OperationBuilder::new()
        .tag("Health")
        .operation_id(Some("health_check"))
        .responses(
            ResponsesBuilder::new()
                .response("200", health_response("Service and database are healthy"))
                .response("503", health_response("Database health check failed"))
                .build(),
        )
        .build();
    PathItemBuilder::new()
        .operation(HttpMethod::Get, op)
        .build()
}

pub fn build_openapi_document() -> OpenApiDoc {
    let mut doc = PresenceOpenApi::openapi();
    doc.paths
        .paths
        .insert("/health".to_owned(), health_path_item());
    doc.merge(core_presence::CorePresenceOpenApi::openapi());
    doc.merge(records_periods::RecordsPeriodsOpenApi::openapi());
    doc.merge(patterns_leave::PatternsLeaveOpenApi::openapi());
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
