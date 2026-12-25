use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use utoipa::OpenApi as OpenApiTrait;
use utoipa::openapi::path::Operation;
use utoipa::openapi::security::{
    ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityRequirement, SecurityScheme,
};
use utoipa::openapi::{Components, ContentBuilder, OpenApi, Ref, RefOr, Response, ResponseBuilder};

use crate::error::ErrorEnvelope;
use crate::health::HealthResponse;
use crate::pagination::SortOrder;
use crate::provisioning::PROVISIONING_HEADER;
use crate::response::PaginationMeta;

const BEARER: &str = "bearerAuth";
const PROVISIONING: &str = "provisioningToken";
const UNAUTHORIZED: &str = "Unauthorized";
const FORBIDDEN: &str = "Forbidden";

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
    for (name, description) in [
        (UNAUTHORIZED, "The caller is not signed in"),
        (FORBIDDEN, "The caller may not do this"),
    ] {
        components
            .responses
            .insert(name.to_owned(), refusal(description).into());
    }
    let signed_in = SecurityRequirement::new(BEARER, Vec::<String>::new());
    for item in doc.paths.paths.values_mut() {
        let operations = [
            &mut item.get,
            &mut item.post,
            &mut item.put,
            &mut item.patch,
            &mut item.delete,
        ];
        for operation in operations.into_iter().flatten() {
            add_refusals(operation, &signed_in);
        }
    }
    doc.security = Some(vec![signed_in]);
    version.clone_into(&mut doc.info.version);
    doc
}

fn refusal(description: &str) -> Response {
    let body = ContentBuilder::new().schema(Some(Ref::from_schema_name("ErrorEnvelope")));
    ResponseBuilder::new()
        .description(description)
        .content("application/json", body.build())
        .build()
}

fn add_refusals(operation: &mut Operation, signed_in: &SecurityRequirement) {
    let callers = operation.security.as_deref();
    if callers.is_some_and(|callers| callers.contains(&SecurityRequirement::default())) {
        return;
    }
    let answers = &mut operation.responses.responses;
    if callers.is_none_or(|callers| callers.contains(signed_in)) {
        let forbidden = Ref::from_response_name(FORBIDDEN);
        answers.insert("403".to_owned(), RefOr::Ref(forbidden));
    }
    let unauthorized = Ref::from_response_name(UNAUTHORIZED);
    answers.insert("401".to_owned(), RefOr::Ref(unauthorized));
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
