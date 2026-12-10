mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use common::{TestHarness, TestResult};
use presence_service::openapi::build_openapi_document;
use presence_service::shared::device_auth::issue_device_token;
use serde_json::{Map, Value};
use sqlx::PgPool;
use tower::ServiceExt as _;

const HTTP_METHODS: [&str; 7] = ["get", "post", "put", "patch", "delete", "head", "options"];

const EXPECTED_OPERATIONS: [(&str, &str); 57] = [
    ("/health", "get"),
    ("/presence/devices", "get"),
    ("/presence/devices", "post"),
    ("/presence/devices/{id}/rotate-token", "post"),
    ("/presence/devices/{id}", "patch"),
    ("/presence/devices/{id}", "delete"),
    ("/presence/credentials", "get"),
    ("/presence/credentials", "post"),
    ("/presence/credentials/print", "get"),
    ("/presence/credentials/{id}", "get"),
    ("/presence/credentials/{id}/revoke", "post"),
    ("/presence/credentials/{id}/replace", "post"),
    ("/presence/scans/pair", "post"),
    ("/presence/scans/unpair", "post"),
    ("/presence/scans/clock", "get"),
    ("/presence/scans", "get"),
    ("/presence/scans", "post"),
    ("/presence/scans/batch", "post"),
    ("/presence/daily-records", "get"),
    ("/presence/daily-records", "post"),
    ("/presence/daily-records/me", "get"),
    ("/presence/daily-records/recap", "get"),
    ("/presence/daily-records/recap/export", "get"),
    ("/presence/daily-records/{id}", "get"),
    ("/presence/daily-records/{id}", "patch"),
    ("/daily-presences/by-users", "post"),
    ("/daily-presences/monthly-summary", "post"),
    ("/presence/work-patterns", "get"),
    ("/presence/work-patterns", "post"),
    ("/presence/work-patterns/{id}", "patch"),
    ("/presence/work-patterns/{id}", "delete"),
    ("/presence/work-patterns/{id}/days", "put"),
    ("/presence/work-pattern-assignments", "get"),
    ("/presence/work-pattern-assignments", "post"),
    ("/presence/non-working-days", "get"),
    ("/presence/non-working-days/bulk", "post"),
    ("/presence/non-working-days/{id}", "patch"),
    ("/presence/non-working-days/{id}", "delete"),
    ("/presence/leave-types", "get"),
    ("/presence/leave-types", "post"),
    ("/presence/leave-types/{id}", "patch"),
    ("/presence/leave-types/{id}", "delete"),
    ("/presence/leave-requests", "get"),
    ("/presence/leave-requests", "post"),
    ("/presence/leave-requests/me", "get"),
    ("/presence/leave-requests/{id}/approve", "post"),
    ("/presence/leave-requests/{id}/reject", "post"),
    ("/presence/leave-requests/{id}/withdraw", "post"),
    ("/presence/student-absences", "post"),
    ("/presence/leave-balances/me", "get"),
    ("/presence/leave-balances/{userId}", "get"),
    ("/presence/periods", "get"),
    ("/presence/periods/{year}/{month}/close", "post"),
    ("/presence/periods/{year}/{month}/closed", "get"),
    ("/presence/dashboard/attendance-today", "get"),
    ("/presence/dashboard/pending-leaves", "get"),
    ("/presence/dashboard/me", "get"),
];

const FORBIDDEN_ROSTER_IDENTIFIERS: [&str; 17] = [
    "position_id",
    "position_category_id",
    "employment_type_id",
    "KEPALA_SEKOLAH",
    "WAKIL_KEPALA",
    "GURU_MAPEL",
    "WALI_KELAS",
    "STAF_TU",
    "KEPALA_TU",
    "PNS",
    "GTY",
    "GTT",
    "PTY",
    "PTT",
    "HONORER",
    "classroom_id",
    "enrollment_id",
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
                "path parameter '{name}' on {method} {route} not in route template"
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

fn count_operations(paths: &Map<String, Value>) -> Result<usize, Box<dyn std::error::Error>> {
    let mut count = 0usize;
    for item in paths.values() {
        let obj = item.as_object().ok_or("path item must be an object")?;
        for method_key in HTTP_METHODS {
            if obj.contains_key(method_key) {
                count += 1;
            }
        }
    }
    Ok(count)
}

#[test]
fn openapi_document_contains_all_44_paths_and_57_operations() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.title, "241 Presence Service API");
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));

    let doc_json = serde_json::to_value(&doc)?;
    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    assert_eq!(paths.len(), 44);
    assert_eq!(count_operations(paths)?, 57);

    for (route, verb) in EXPECTED_OPERATIONS {
        let item = paths
            .get(route)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("missing OpenAPI path {route}"))?;
        assert!(
            item.contains_key(verb),
            "missing method {verb} on OpenAPI path {route}"
        );
    }

    let health = paths.get("/health").ok_or("missing /health path")?;
    let health_get = health.get("get").ok_or("missing GET /health")?;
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
fn openapi_path_parameters_match_path_templates_and_refs_resolve() -> TestResult {
    let doc_json = serde_json::to_value(build_openapi_document())?;
    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    for (route, item) in paths {
        let obj = item.as_object().ok_or("path item must be an object")?;
        let placeholders = extract_placeholders(route);
        for verb in HTTP_METHODS {
            if let Some(op) = obj.get(verb) {
                let params = collect_operation_params(obj, op);
                assert_operation_path_params(route, verb, &placeholders, &params)?;
            }
        }
    }

    let schemas = doc_json["components"]["schemas"]
        .as_object()
        .ok_or("OpenAPI components.schemas missing")?;
    let mut refs = BTreeSet::new();
    collect_refs(&doc_json, &mut refs);
    if refs.is_empty() {
        return Err("expected OpenAPI document to contain schema refs".into());
    }
    for target in refs {
        let name = target
            .strip_prefix("#/components/schemas/")
            .ok_or_else(|| format!("unexpected $ref target: {target}"))?;
        assert!(
            schemas.contains_key(name),
            "dangling $ref target {target}: schema '{name}' missing"
        );
    }
    Ok(())
}

#[test]
fn openapi_contract_file_matches_emitted_document() -> TestResult {
    let doc = build_openapi_document();
    let canonical = canonicalize(serde_json::to_value(doc)?);
    let expected = format!("{}\n", serde_json::to_string_pretty(&canonical)?);
    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/presence/openapi.json");
    let actual = fs::read_to_string(&contract_path).map_err(|err| {
        format!(
            "failed to read OpenAPI contract at {}: {err}",
            contract_path.display()
        )
    })?;
    assert_eq!(actual, expected);
    Ok(())
}

async fn send_oversized_json(
    app: &Router,
    uri: &str,
    bearer: &str,
    size: usize,
) -> Result<StatusCode, Box<dyn std::error::Error>> {
    let payload = vec![b'a'; size];
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(uri)
                .header(CONTENT_TYPE, "application/json")
                .header(CONTENT_LENGTH, payload.len())
                .header(AUTHORIZATION, format!("Bearer {bearer}"))
                .body(Body::from(payload))?,
        )
        .await?;
    Ok(resp.status())
}

#[sqlx::test(migrations = "./migrations")]
async fn router_enforces_standard_1_mib_and_bulk_2_mib_body_limits(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant("admin-tok", &["presence-devices.create"])
        .await;

    let (device_token, token_hash) = issue_device_token();
    sqlx::query("INSERT INTO presence_devices (name, token_hash, is_active) VALUES ($1, $2, true)")
        .bind("Gerbang Limit")
        .bind(&token_hash)
        .execute(&pool)
        .await?;

    let standard_over = send_oversized_json(
        &harness.router,
        "/presence/devices",
        "admin-tok",
        1024 * 1024 + 128,
    )
    .await?;
    assert_eq!(standard_over, StatusCode::PAYLOAD_TOO_LARGE);

    let bulk_within_2_mib = send_oversized_json(
        &harness.router,
        "/presence/scans/batch",
        &device_token,
        1536 * 1024,
    )
    .await?;
    assert_ne!(bulk_within_2_mib, StatusCode::PAYLOAD_TOO_LARGE);

    let bulk_over = send_oversized_json(
        &harness.router,
        "/presence/scans/batch",
        &device_token,
        2 * 1024 * 1024 + 128,
    )
    .await?;
    assert_eq!(bulk_over, StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), std::io::Error> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn source_tree_contains_zero_forbidden_hr_or_academic_roster_identifiers() -> TestResult {
    let src_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err("expected Rust source files under src/".into());
    }

    for file in files {
        let contents = fs::read_to_string(&file)?;
        for forbidden in FORBIDDEN_ROSTER_IDENTIFIERS {
            assert!(
                !contents.contains(forbidden),
                "forbidden roster identifier '{forbidden}' found in {}",
                file.display()
            );
        }
    }
    Ok(())
}
