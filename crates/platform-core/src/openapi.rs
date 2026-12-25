use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use utoipa::OpenApi as OpenApiTrait;
use utoipa::openapi::security::{
    ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityRequirement, SecurityScheme,
};
use utoipa::openapi::{Components, OpenApi};

use crate::error::ErrorEnvelope;
use crate::health::HealthResponse;
use crate::pagination::SortOrder;
use crate::provisioning::PROVISIONING_HEADER;
use crate::response::PaginationMeta;

const BEARER: &str = "bearerAuth";
const PROVISIONING: &str = "provisioningToken";

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    security(()),
    responses(
        (status = 200, description = "Service healthy", body = HealthResponse),
        (status = 503, description = "Service unhealthy", body = HealthResponse),
    )
)]
#[expect(dead_code, reason = "describes the route of health::health_router")]
fn handle_health() {}

#[derive(OpenApiTrait)]
#[openapi(
    paths(handle_health),
    components(schemas(ErrorEnvelope, PaginationMeta, SortOrder))
)]
struct SharedApi;

#[must_use]
pub fn document(mut doc: OpenApi, version: &str) -> OpenApi {
    doc.merge(SharedApi::openapi());
    let components = doc.components.get_or_insert_with(Components::new);
    let bearer = HttpBuilder::new()
        .scheme(HttpAuthScheme::Bearer)
        .bearer_format("JWT")
        .build();
    components.add_security_scheme(BEARER, SecurityScheme::Http(bearer));
    let header = ApiKey::Header(ApiKeyValue::new(PROVISIONING_HEADER));
    components.add_security_scheme(PROVISIONING, SecurityScheme::ApiKey(header));
    let signed_in = SecurityRequirement::new(BEARER, Vec::<String>::new());
    doc.security = Some(vec![signed_in]);
    version.clone_into(&mut doc.info.version);
    doc
}

fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            Value::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (key, canonicalize(value)))
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.into_iter().map(canonicalize).collect()),
        other => other,
    }
}

pub fn emit(doc: OpenApi, contract: &Path) -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    emit_with(&args, doc, contract)
}

pub fn emit_with(args: &[String], doc: OpenApi, contract: &Path) -> Result<(), Box<dyn Error>> {
    let value = canonicalize(serde_json::to_value(doc)?);
    let rendered = format!("{}\n", serde_json::to_string_pretty(&value)?);
    let path_after = |flag: &str| {
        let position = args.iter().position(|arg| arg == flag)?;
        Some(
            args.get(position + 1)
                .map_or_else(|| contract.to_path_buf(), PathBuf::from),
        )
    };
    if let Some(target) = path_after("--check") {
        if fs::read_to_string(&target).unwrap_or_default() != rendered {
            return Err(format!("stale OpenAPI contract at {}", target.display()).into());
        }
        return Ok(());
    }
    if let Some(target) = path_after("--write") {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, rendered)?;
        return Ok(());
    }
    print!("{rendered}");
    Ok(())
}
