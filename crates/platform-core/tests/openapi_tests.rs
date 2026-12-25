use platform_core::openapi::{document, emit_with};
use serde_json::{Value, json};
use utoipa::openapi::{InfoBuilder, OpenApi, OpenApiBuilder};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn doc() -> OpenApi {
    let own = OpenApiBuilder::new().info(InfoBuilder::new().title("t").build());
    document(own.build(), "1.2.3")
}

#[test]
fn every_document_has_the_same_shared_parts() -> TestResult {
    let doc = serde_json::to_value(doc())?;
    assert_eq!(doc.pointer("/info/version"), Some(&json!("1.2.3")));
    assert_eq!(
        doc.pointer("/security"),
        Some(&json!([{ "bearerAuth": [] }]))
    );
    let health = doc.pointer("/paths/~1health/get").ok_or("no /health")?;
    assert_eq!(
        health.pointer("/operationId"),
        Some(&json!("handle_health"))
    );
    assert_eq!(health.pointer("/security"), Some(&json!([{}])));
    let schemes = doc.pointer("/components/securitySchemes");
    let names = |value: Option<&Value>| -> Vec<String> {
        let object = value.and_then(Value::as_object);
        object.map_or_else(Vec::new, |map| map.keys().cloned().collect())
    };
    assert_eq!(names(schemes), ["bearerAuth", "provisioningToken"]);
    assert_eq!(
        names(doc.pointer("/components/schemas")),
        [
            "ErrorEnvelope",
            "HealthInfo",
            "HealthResponse",
            "HealthStatusDetail",
            "PaginationMeta",
            "SortOrder"
        ]
    );
    Ok(())
}

#[test]
fn check_fails_on_a_one_character_difference() -> TestResult {
    let path = std::env::temp_dir().join(format!("contract-{}.json", std::process::id()));
    let write = [
        "emit".to_owned(),
        "--write".to_owned(),
        path.display().to_string(),
    ];
    let check = ["emit".to_owned(), "--check".to_owned()];
    emit_with(&write, doc(), &path)?;
    emit_with(&check, doc(), &path)?;
    let written = std::fs::read_to_string(&path)?;
    assert!(written.contains("handle_health"));
    std::fs::write(&path, written.replacen('t', "u", 1))?;
    assert!(emit_with(&check, doc(), &path).is_err());
    std::fs::remove_file(path)?;
    Ok(())
}

#[test]
fn check_compares_the_path_given_after_the_flag() -> TestResult {
    let dir = std::env::temp_dir().join(format!("contract-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let contract = dir.join("contract.json");
    let stale = dir.join("stale.json");
    let write = ["emit".to_owned(), "--write".to_owned()];
    emit_with(&write, doc(), &contract)?;
    std::fs::write(&stale, "{}")?;
    let check = |path: &std::path::Path| {
        let args = [
            "emit".to_owned(),
            "--check".to_owned(),
            path.display().to_string(),
        ];
        emit_with(&args, doc(), &contract)
    };
    assert!(check(&stale).is_err_and(|err| err.to_string().contains("stale.json")));
    check(&contract)?;
    std::fs::remove_dir_all(dir)?;
    Ok(())
}
