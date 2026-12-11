use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use admission_service::openapi::build_openapi_document;
use serde_json::{Map, Value};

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
        .join("contracts/admission/openapi.json")
}

fn path_arg(args: &[String], flag: &str) -> Option<PathBuf> {
    let pos = args.iter().position(|arg| arg == flag)?;
    let target = args
        .get(pos + 1)
        .filter(|next| !next.starts_with("--"))
        .map_or_else(default_contract_path, PathBuf::from);
    Some(target)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let doc = build_openapi_document();
    let value = canonicalize(serde_json::to_value(doc)?);
    let rendered = format!("{}\n", serde_json::to_string_pretty(&value)?);

    if let Some(target) = path_arg(&args, "--check") {
        let current = fs::read_to_string(&target).unwrap_or_default();
        if current != rendered {
            return Err(format!("stale OpenAPI contract at {}", target.display()).into());
        }
        return Ok(());
    }

    if let Some(target) = path_arg(&args, "--write") {
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, rendered)?;
        return Ok(());
    }

    print!("{rendered}");
    Ok(())
}
