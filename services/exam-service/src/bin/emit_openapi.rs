use std::fs;
use std::path::PathBuf;

use exam_service::openapi::render_openapi_json;

fn default_contract_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/exam/openapi.json")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let rendered = render_openapi_json()?;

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
