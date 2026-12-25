mod core_presence;
mod patterns_leave;
mod records_periods;

use platform_core::openapi::document;
use utoipa::OpenApi;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::{Components, OpenApi as OpenApiDoc};

#[derive(OpenApi)]
#[openapi(info(title = "241 Presence Service API"))]
pub struct PresenceOpenApi;

pub fn build_openapi_document() -> OpenApiDoc {
    let mut doc = PresenceOpenApi::openapi();
    doc.merge(core_presence::CorePresenceOpenApi::openapi());
    doc.merge(records_periods::RecordsPeriodsOpenApi::openapi());
    doc.merge(patterns_leave::PatternsLeaveOpenApi::openapi());
    let mut doc = document(doc, env!("CARGO_PKG_VERSION"));
    let device = HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build();
    doc.components
        .get_or_insert_with(Components::new)
        .add_security_scheme("deviceToken", SecurityScheme::Http(device));
    doc
}
