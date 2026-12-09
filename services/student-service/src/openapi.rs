use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;

use crate::modules::enrollments::EnrollmentsApi;
use crate::modules::graduations::GraduationsApi;
use crate::modules::parents::ParentsApi;
use crate::modules::participant_numbers::ParticipantNumbersApi;
use crate::modules::promotions::PromotionsApi;
use crate::modules::student_parents::StudentParentsApi;
use crate::modules::students::StudentsApi;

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
    info(title = "241 Student Service API"),
    paths(handle_health),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
    ))
)]
pub struct StudentOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = StudentOpenApi::openapi();
    doc.merge(StudentsApi::openapi());
    doc.merge(ParticipantNumbersApi::openapi());
    doc.merge(ParentsApi::openapi());
    doc.merge(StudentParentsApi::openapi());
    doc.merge(EnrollmentsApi::openapi());
    doc.merge(GraduationsApi::openapi());
    doc.merge(PromotionsApi::openapi());
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
