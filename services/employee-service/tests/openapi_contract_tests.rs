use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use employee_service::openapi::build_openapi_document;
use serde_json::{Map, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const HTTP_METHODS: [&str; 7] = ["get", "post", "put", "patch", "delete", "head", "options"];

const MONEY_FIELDS: [&str; 7] = [
    "gross",
    "deductions",
    "net",
    "amount",
    "rate",
    "previousNet",
    "currentNet",
];

const PAYROLL_MONEY_SCHEMAS: [&str; 8] = [
    "PayrollRunTotalsDto",
    "SalaryAssignmentDto",
    "CreateSalaryAssignmentInput",
    "PayslipLineDto",
    "PayslipDetailDto",
    "PayslipSummaryDto",
    "PayslipNetChange",
    "PreviousDraftComparison",
];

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

fn is_int64_integer(schema: &Value) -> bool {
    let is_int64 = schema.get("format").and_then(Value::as_str) == Some("int64");
    let is_integer = match schema.get("type") {
        Some(Value::String(ty)) => ty == "integer",
        Some(Value::Array(types)) => {
            types.iter().any(|v| v.as_str() == Some("integer"))
                && types
                    .iter()
                    .all(|v| matches!(v.as_str(), Some("integer" | "null")))
        }
        _ => false,
    };
    is_int64 && is_integer
}

#[test]
fn openapi_document_contains_all_42_paths_and_60_operations() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    let doc_json = serde_json::to_value(&doc)?;
    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    assert_eq!(paths.len(), 42);

    let mut operation_count = 0usize;
    for item in paths.values() {
        let obj = item.as_object().ok_or("path item must be an object")?;
        for method_key in HTTP_METHODS {
            if obj.contains_key(method_key) {
                operation_count += 1;
            }
        }
    }
    assert_eq!(operation_count, 60);

    let health = paths.get("/health").ok_or("missing /health path")?;
    let health_get = health.get("get").ok_or("missing GET /health operation")?;
    assert_eq!(
        health_get["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/HealthResponse"
    );
    assert_eq!(
        health_get["responses"]["503"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/HealthResponse"
    );
    Ok(())
}

#[test]
fn openapi_payroll_money_fields_are_int64_integers() -> TestResult {
    let doc_json = serde_json::to_value(build_openapi_document())?;
    let schemas = doc_json["components"]["schemas"]
        .as_object()
        .ok_or("OpenAPI components.schemas missing")?;

    let mut checked = 0usize;
    for schema_name in PAYROLL_MONEY_SCHEMAS {
        let schema = schemas
            .get(schema_name)
            .ok_or_else(|| format!("missing payroll schema {schema_name}"))?;
        let props = schema["properties"]
            .as_object()
            .ok_or_else(|| format!("schema {schema_name} missing properties"))?;
        for (prop_name, prop_schema) in props {
            if MONEY_FIELDS.contains(&prop_name.as_str()) {
                assert!(
                    is_int64_integer(prop_schema),
                    "{schema_name}.{prop_name} must be integer(int64), got {prop_schema}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 15);
    Ok(())
}

#[test]
fn openapi_contract_file_matches_emitted_document() -> TestResult {
    let doc = build_openapi_document();
    let canonical = canonicalize(serde_json::to_value(doc)?);
    let expected = format!("{}\n", serde_json::to_string_pretty(&canonical)?);
    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/employee/openapi.json");
    let actual = fs::read_to_string(&contract_path).map_err(|err| {
        format!(
            "failed to read OpenAPI contract at {}: {err}",
            contract_path.display()
        )
    })?;
    assert_eq!(actual, expected);
    Ok(())
}
