use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::openapi::path::{HttpMethod, OperationBuilder, PathItem};
use utoipa::openapi::response::ResponseBuilder;
use utoipa::openapi::schema::Ref;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::{Components, ContentBuilder};
use utoipa::{OpenApi, ToSchema};

use crate::shared::day::Day;
use crate::shared::person_refs::{
    EmployeePersonRef, StudentPersonRef, UserProfileNameDto, UserRefDto,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Academic Service API"),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        Day,
        UserProfileNameDto,
        UserRefDto,
        EmployeePersonRef,
        StudentPersonRef,
    ))
)]
pub struct AcademicOpenApi;

fn register_security_schemes(doc: &mut utoipa::openapi::OpenApi) {
    let components = doc.components.get_or_insert_with(Components::new);
    components.add_security_scheme(
        "bearerAuth",
        SecurityScheme::Http(
            HttpBuilder::new()
                .scheme(HttpAuthScheme::Bearer)
                .bearer_format("JWT")
                .build(),
        ),
    );
    components.add_security_scheme(
        "provisioningToken",
        SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("x-provisioning-token"))),
    );
}

fn register_health_path(doc: &mut utoipa::openapi::OpenApi) {
    let schema = HealthResponse::name();
    let content = ContentBuilder::new()
        .schema(Some(Ref::from_schema_name(schema.as_ref())))
        .build();
    let ok = ResponseBuilder::new()
        .description("Service healthy")
        .content("application/json", content.clone())
        .build();
    let unavailable = ResponseBuilder::new()
        .description("Service unhealthy")
        .content("application/json", content)
        .build();
    let op = OperationBuilder::new()
        .tag("Health")
        .operation_id(Some("handle_health".to_owned()))
        .response("200", ok)
        .response("503", unavailable)
        .build();
    doc.paths
        .paths
        .insert("/health".to_owned(), PathItem::new(HttpMethod::Get, op));
}

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = AcademicOpenApi::openapi();
    register_security_schemes(&mut doc);
    register_health_path(&mut doc);
    crate::modules::merge_openapi(&mut doc);
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
