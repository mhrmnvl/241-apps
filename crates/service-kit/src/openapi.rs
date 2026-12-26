use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use utoipa::OpenApi as OpenApiTrait;
use utoipa::openapi::path::Operation;
use utoipa::openapi::security::{
    ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityRequirement, SecurityScheme,
};
use utoipa::openapi::{
    Components, Content, ContentBuilder, OpenApi, Ref, RefOr, Response, ResponseBuilder,
};

use crate::error::ErrorEnvelope;
use crate::health::HealthResponse;
use crate::pagination::SortOrder;
use crate::provisioning::PROVISIONING_HEADER;
use crate::response::PaginationMeta;

const BEARER: &str = "bearerAuth";
const PROVISIONING: &str = "provisioningToken";
const REFUSALS: [(&str, &str, &str); 9] = [
    ("400", "BadRequest", "The request is wrong by itself"),
    ("401", "Unauthorized", "The caller is not signed in"),
    ("403", "Forbidden", "The caller may not do this"),
    ("404", "NotFound", "The address names nothing"),
    ("409", "Conflict", "The stored data refuse it now"),
    ("413", "TooLarge", "The file or body is too large"),
    ("422", "InvalidBody", "The body does not fit the contract"),
    (
        "429",
        "TooManyRequests",
        "Too many requests in a short time",
    ),
    (
        "503",
        "Unavailable",
        "A service that this one needs does not answer",
    ),
];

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
    for (_, name, description) in REFUSALS {
        let answer = ResponseBuilder::new()
            .description(description)
            .content("application/json", error_content())
            .build();
        components
            .responses
            .insert(name.to_owned(), RefOr::T(answer));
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

fn error_content() -> Content {
    ContentBuilder::new()
        .schema(Some(Ref::from_schema_name("ErrorEnvelope")))
        .build()
}

fn add_refusals(operation: &mut Operation, signed_in: &SecurityRequirement) {
    let callers = operation.security.as_deref();
    let is_public = callers.is_some_and(|all| all.contains(&SecurityRequirement::default()));
    let has_parameters = operation
        .parameters
        .as_ref()
        .is_some_and(|all| !all.is_empty());
    let has_body = operation.request_body.is_some();
    let possible = [
        ("400", has_parameters || has_body),
        ("401", !is_public),
        ("403", callers.is_none_or(|all| all.contains(signed_in))),
        ("413", has_body),
        ("422", has_body),
    ];
    let answers = &mut operation.responses.responses;
    for (status, _) in possible.into_iter().filter(|(_, applies)| *applies) {
        answers
            .entry(status.to_owned())
            .or_insert_with(|| Response::new("").into());
    }
    for (status, name, _) in REFUSALS {
        let Some(RefOr::T(answer)) = answers.get_mut(status) else {
            continue;
        };
        if !answer.content.is_empty() {
            continue;
        }
        if answer.description.is_empty() {
            answers.insert(status.to_owned(), Ref::from_response_name(name).into());
        } else {
            answer
                .content
                .insert("application/json".to_owned(), error_content().into());
        }
    }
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
