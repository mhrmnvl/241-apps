use std::collections::{BTreeMap, BTreeSet};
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

fn extract_placeholders(route: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = route;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            break;
        };
        out.insert(after[..end].to_owned());
        rest = &after[end + 1..];
    }
    out
}

fn collect_refs(value: &Value, refs: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(r)) = map.get("$ref") {
                refs.insert(r.clone());
            }
            for v in map.values() {
                collect_refs(v, refs);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_refs(item, refs);
            }
        }
        _ => {}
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

fn collect_operation_params<'a>(item: &'a Map<String, Value>, op: &'a Value) -> Vec<&'a Value> {
    let mut params = Vec::new();
    if let Some(list) = item.get("parameters").and_then(Value::as_array) {
        params.extend(list);
    }
    if let Some(list) = op.get("parameters").and_then(Value::as_array) {
        params.extend(list);
    }
    params
}

fn assert_operation_path_params(
    route: &str,
    method: &str,
    placeholders: &BTreeSet<String>,
    params: &[&Value],
) -> TestResult {
    let mut path_params = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for param in params {
        let name = param["name"]
            .as_str()
            .ok_or("OpenAPI parameter missing name")?;
        let location = param["in"].as_str().ok_or("OpenAPI parameter missing in")?;
        assert!(
            seen.insert((name.to_owned(), location.to_owned())),
            "duplicate parameter {name} in {location} on {method} {route}"
        );
        if location == "path" {
            assert!(
                placeholders.contains(name),
                "path parameter '{name}' on {method} {route} not in route template (missing parameter_in = Query?)"
            );
            path_params.insert(name.to_owned());
        }
    }
    assert_eq!(
        path_params, *placeholders,
        "route template placeholders mismatch path params on {method} {route}"
    );
    Ok(())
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
fn openapi_path_parameters_match_path_templates() -> TestResult {
    let doc_json = serde_json::to_value(build_openapi_document())?;
    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    for (route, item) in paths {
        let obj = item.as_object().ok_or("path item must be an object")?;
        let placeholders = extract_placeholders(route);
        for method in HTTP_METHODS {
            if let Some(op) = obj.get(method) {
                let params = collect_operation_params(obj, op);
                assert_operation_path_params(route, method, &placeholders, &params)?;
            }
        }
    }
    Ok(())
}

#[test]
fn openapi_refs_resolve_to_component_schemas() -> TestResult {
    let doc_json = serde_json::to_value(build_openapi_document())?;
    let schemas = doc_json["components"]["schemas"]
        .as_object()
        .ok_or("OpenAPI components.schemas missing")?;
    let mut refs = BTreeSet::new();
    collect_refs(&doc_json, &mut refs);
    assert!(!refs.is_empty());
    for target in refs {
        let name = target
            .strip_prefix("#/components/schemas/")
            .ok_or_else(|| format!("unexpected $ref target: {target}"))?;
        assert!(
            schemas.contains_key(name),
            "dangling $ref target {target}: schema '{name}' missing from components.schemas"
        );
    }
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
