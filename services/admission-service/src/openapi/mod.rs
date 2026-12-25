mod applicant;
mod applications;
mod catalog;
mod content;
mod decisions;
mod document_reviews;
mod enrollments;
mod internal;
mod late_documents;
mod payments;

use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;
use utoipa::openapi::content::ContentBuilder;
use utoipa::openapi::path::{HttpMethod, OperationBuilder, PathItem, PathItemBuilder};
use utoipa::openapi::response::{ResponseBuilder, ResponsesBuilder};
use utoipa::openapi::schema::Ref;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::{Components, OpenApi as OpenApiDoc, RefOr};

use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionNotificationType,
    AdmissionPaymentStatus, AdmissionStatus, AdmissionType, ParentRelation,
};
use platform_core::gender::UserGender;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Admission Service API"),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        UserGender,
        AdmissionType,
        AdmissionStatus,
        AdmissionDocumentRequirement,
        AdmissionDocumentStatus,
        AdmissionPaymentStatus,
        AdmissionNotificationType,
        ParentRelation,
    ))
)]
pub struct AdmissionOpenApi;

fn register_security_schemes(doc: &mut OpenApiDoc) {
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
    let mut doc = AdmissionOpenApi::openapi();
    register_security_schemes(&mut doc);
    doc.paths
        .paths
        .insert("/health".to_owned(), health_path_item());
    catalog::merge_catalog(&mut doc);
    content::merge_content(&mut doc);
    applicant::merge_applicant(&mut doc);
    applications::merge_applications(&mut doc);
    document_reviews::merge_document_reviews(&mut doc);
    payments::merge_payments(&mut doc);
    decisions::merge_decisions(&mut doc);
    enrollments::merge_enrollments(&mut doc);
    late_documents::merge_late_documents(&mut doc);
    internal::merge_internal(&mut doc);
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
