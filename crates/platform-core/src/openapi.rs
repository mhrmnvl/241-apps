use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use utoipa::ToSchema;
use utoipa::openapi::path::{HttpMethod, OperationBuilder, PathItem};
use utoipa::openapi::response::ResponseBuilder;
use utoipa::openapi::schema::Ref;
use utoipa::openapi::{ContentBuilder, OpenApi};

use crate::health::HealthResponse;

#[must_use]
pub fn health_path_item() -> PathItem {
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
    let operation = OperationBuilder::new()
        .tag("Health")
        .operation_id(Some("handle_health".to_owned()))
        .response("200", ok)
        .response("503", unavailable)
        .build();
    PathItem::new(HttpMethod::Get, operation)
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
