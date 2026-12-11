use std::collections::BTreeMap;

use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use serde_json::{Map, Value};
use utoipa::OpenApi;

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
    info(title = "241 Exam Service API"),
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
pub struct ExamOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = ExamOpenApi::openapi();
    crate::modules::merge_openapi(&mut doc);
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}

fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> =
                map.into_iter().map(|(k, v)| (k, canonicalize(v))).collect();
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(canonicalize).collect()),
        other => other,
    }
}

pub fn render_openapi_json() -> Result<String, serde_json::Error> {
    let doc = build_openapi_document();
    let value = canonicalize(serde_json::to_value(doc)?);
    let rendered = serde_json::to_string_pretty(&value)?;
    Ok(format!("{rendered}\n"))
}
