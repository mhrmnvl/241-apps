use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use serde_json::{Map, Value};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 HR Service API"),
    components(schemas(ErrorEnvelope, HealthResponse, HealthInfo, HealthStatusDetail))
)]
struct HrOpenApi;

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

fn default_contract_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/hr/openapi.json")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let mut doc = HrOpenApi::openapi();
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    let value = canonicalize(serde_json::to_value(doc)?);
    let rendered = format!("{}\n", serde_json::to_string_pretty(&value)?);

    if args.iter().any(|arg| arg == "--check") {
        let target = default_contract_path();
        let current = fs::read_to_string(&target).unwrap_or_default();
        if current != rendered {
            return Err(format!("stale OpenAPI contract at {}", target.display()).into());
        }
        return Ok(());
    }

    if let Some(pos) = args.iter().position(|arg| arg == "--write") {
        let target = args
            .get(pos + 1)
            .map_or_else(default_contract_path, PathBuf::from);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, rendered)?;
        return Ok(());
    }

    print!("{rendered}");
    Ok(())
}
