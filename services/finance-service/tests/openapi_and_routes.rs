use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::build_router;
use finance_service::openapi::build_openapi_document;
use finance_service::platform::academic_lookup::HttpAcademicLookup;
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::HttpIdentityLookup;
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::HttpStudentLookup;
use finance_service::state::FinanceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Map, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const HTTP_METHODS: [&str; 7] = ["get", "post", "put", "patch", "delete", "head", "options"];

const ALLOWED_NUMBER_FIELDS: [&str; 5] = [
    "absorptionPercent",
    "inflowRealizationPercent",
    "outflowAbsorptionPercent",
    "activeBudgetAbsorptionPercent",
    "progressPercent",
];

const REPRESENTATIVE_INT64_MONEY_FIELDS: [(&str, &str); 11] = [
    ("JournalLineDto", "debit"),
    ("JournalLineDto", "credit"),
    ("CashTransactionDto", "amount"),
    ("StudentBillDto", "totalAmount"),
    ("StudentPaymentDto", "totalAmount"),
    ("StudentSavingsAccountDto", "currentBalance"),
    ("BudgetLineDto", "plannedAmount"),
    ("BudgetRealizationLineDto", "plannedAmount"),
    ("BudgetRealizationTotalsDto", "plannedOutflow"),
    ("DashboardResponseDto", "totalCashBalance"),
    ("PayrollRunTotalsRef", "net"),
];

const EXPECTED_OPERATIONS: [(&str, &str); 123] = [
    ("get", "/health"),
    ("get", "/finance-accounts"),
    ("post", "/finance-accounts"),
    ("patch", "/finance-accounts/{id}"),
    ("patch", "/finance-accounts/{id}/status"),
    ("delete", "/finance-accounts/{id}"),
    ("get", "/finance-cash-accounts"),
    ("post", "/finance-cash-accounts"),
    ("patch", "/finance-cash-accounts/{id}"),
    ("patch", "/finance-cash-accounts/{id}/status"),
    ("get", "/finance-funds"),
    ("post", "/finance-funds"),
    ("patch", "/finance-funds/{id}"),
    ("patch", "/finance-funds/{id}/status"),
    ("delete", "/finance-funds/{id}"),
    ("get", "/finance-funds/categories"),
    ("get", "/finance-funds/{fundId}/categories"),
    ("post", "/finance-funds/{fundId}/categories"),
    ("patch", "/finance-funds/{fundId}/categories/{categoryId}"),
    (
        "patch",
        "/finance-funds/{fundId}/categories/{categoryId}/status",
    ),
    ("get", "/finance-periods"),
    ("post", "/finance-periods/{year}/{month}/close"),
    ("post", "/finance-periods/{year}/{month}/reopen"),
    ("get", "/finance-journals"),
    ("get", "/finance-journals/{id}"),
    ("post", "/finance-journals"),
    ("post", "/finance-journals/opening-balance"),
    ("post", "/finance-journals/{id}/reverse"),
    ("get", "/finance-transactions"),
    ("get", "/finance-transactions/{id}"),
    ("post", "/finance-transactions"),
    ("patch", "/finance-transactions/{id}"),
    ("post", "/finance-transactions/{id}/submit"),
    ("post", "/finance-transactions/{id}/approve"),
    ("post", "/finance-transactions/{id}/reject"),
    ("post", "/finance-transactions/{id}/void"),
    ("get", "/finance-transactions/{id}/proof"),
    ("put", "/finance-transactions/{id}/proof"),
    ("get", "/finance-cash-transfers"),
    ("post", "/finance-cash-transfers"),
    ("post", "/finance-cash-transfers/{id}/void"),
    ("get", "/finance-fund-transfers"),
    ("post", "/finance-fund-transfers"),
    ("post", "/finance-fund-transfers/{id}/void"),
    ("get", "/finance-fee-configs/types"),
    ("post", "/finance-fee-configs/types"),
    ("patch", "/finance-fee-configs/types/{id}"),
    ("get", "/finance-fee-configs/packages"),
    ("post", "/finance-fee-configs/packages"),
    ("patch", "/finance-fee-configs/packages/{id}"),
    ("get", "/finance-fee-configs/concessions"),
    ("post", "/finance-fee-configs/concessions"),
    ("patch", "/finance-fee-configs/concessions/{id}"),
    ("get", "/finance-bills"),
    ("get", "/finance-bills/{id}"),
    ("post", "/finance-bills"),
    ("post", "/finance-bills/bulk-spp"),
    ("post", "/finance-bills/{id}/adjust"),
    ("post", "/finance-bills/{id}/void"),
    ("get", "/finance-payments"),
    ("get", "/finance-payments/{id}"),
    ("get", "/finance-payments/{id}/receipt"),
    ("post", "/finance-payments"),
    ("post", "/finance-payments/{id}/void"),
    ("get", "/finance-payments/{id}/proof"),
    ("put", "/finance-payments/{id}/proof"),
    ("get", "/finance-payments/transfer-confirmations"),
    ("get", "/finance-payments/transfer-confirmations/{id}/proof"),
    (
        "post",
        "/finance-payments/transfer-confirmations/{id}/approve",
    ),
    (
        "post",
        "/finance-payments/transfer-confirmations/{id}/reject",
    ),
    ("get", "/finance-payments/deposits/unremitted"),
    ("get", "/finance-payments/deposits"),
    ("get", "/finance-payments/deposits/{id}"),
    ("post", "/finance-payments/deposits"),
    ("patch", "/finance-payments/deposits/{id}"),
    ("post", "/finance-payments/deposits/{id}/submit"),
    ("post", "/finance-payments/deposits/{id}/receive"),
    ("post", "/finance-payments/deposits/{id}/reject"),
    ("get", "/finance-savings"),
    ("get", "/finance-savings/{userId}/transactions"),
    ("post", "/finance-savings/deposit"),
    ("post", "/finance-savings/withdraw"),
    ("post", "/finance-savings/transactions/{id}/void"),
    ("get", "/me/finance/summary"),
    ("get", "/me/finance/bills"),
    ("get", "/me/finance/payments"),
    ("get", "/me/finance/payments/{id}/receipt"),
    ("get", "/me/finance/savings"),
    ("get", "/me/finance/bank-accounts"),
    ("get", "/me/finance/transfer-confirmations"),
    ("post", "/me/finance/transfer-confirmations"),
    ("get", "/me/finance/transfer-confirmations/{id}/proof"),
    ("get", "/finance-integrations/admission-payments"),
    ("post", "/finance-integrations/admission-payments/post"),
    ("get", "/finance-integrations/payroll-runs"),
    ("post", "/finance-integrations/payroll-runs/post"),
    ("get", "/finance-budgets"),
    ("get", "/finance-budgets/{id}"),
    ("post", "/finance-budgets"),
    ("patch", "/finance-budgets/{id}"),
    ("post", "/finance-budgets/{id}/approve"),
    ("post", "/finance-budgets/{id}/revise"),
    ("get", "/finance-budgets/{id}/realization"),
    ("get", "/finance-budgets/{id}/realization/export"),
    ("get", "/finance-dashboard"),
    ("get", "/finance-reports/cashbook"),
    ("get", "/finance-reports/fund-cashbook"),
    ("get", "/finance-reports/general-ledger"),
    ("get", "/finance-reports/trial-balance"),
    ("get", "/finance-reports/activity"),
    ("get", "/finance-reports/balance-sheet"),
    ("get", "/finance-reports/cash-flow"),
    ("get", "/finance-reports/arrears"),
    ("get", "/finance-reports/student-bills/{userId}"),
    ("get", "/finance-reports/savings-recap"),
    ("get", "/finance-reports/savings-card/{userId}"),
    ("get", "/finance-reports/{reportType}/export"),
    ("get", "/finance-references/academic-years"),
    ("get", "/finance-references/semesters"),
    ("get", "/finance-references/grades"),
    ("get", "/finance-references/classrooms"),
    ("get", "/finance-references/students"),
    ("get", "/finance-references/applicants"),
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
            if let Some(Value::String(target)) = map.get("$ref") {
                refs.insert(target.clone());
            }
            for child in map.values() {
                collect_refs(child, refs);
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

fn is_number_schema(schema: &Value) -> bool {
    match schema.get("type") {
        Some(Value::String(ty)) => ty == "number",
        Some(Value::Array(types)) => types.iter().any(|v| v.as_str() == Some("number")),
        _ => false,
    }
}

fn audit_float_fields(
    schema_name: &str,
    prop_name: Option<&str>,
    node: &Value,
    violations: &mut Vec<String>,
) {
    let Some(map) = node.as_object() else {
        if let Some(items) = node.as_array() {
            for item in items {
                audit_float_fields(schema_name, prop_name, item, violations);
            }
        }
        return;
    };

    let format = map.get("format").and_then(Value::as_str);
    if format == Some("float") {
        violations.push(format!(
            "{schema_name}.{}: format=float is forbidden",
            prop_name.unwrap_or("<root>")
        ));
    }
    if (is_number_schema(node) || format == Some("double"))
        && !prop_name.is_some_and(|name| ALLOWED_NUMBER_FIELDS.contains(&name))
    {
        violations.push(format!(
            "{schema_name}.{}: unexpected number/double schema {node}",
            prop_name.unwrap_or("<root>")
        ));
    }

    if let Some(props) = map.get("properties").and_then(Value::as_object) {
        for (child_name, child_schema) in props {
            audit_float_fields(schema_name, Some(child_name), child_schema, violations);
        }
    }
    for key in ["items", "additionalProperties", "oneOf", "anyOf", "allOf"] {
        if let Some(child) = map.get(key) {
            audit_float_fields(schema_name, prop_name, child, violations);
        }
    }
}

#[test]
fn openapi_document_contains_exact_99_paths_122_operations_and_roundtrips() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(doc.paths.paths.len(), 100);

    let serialized = serde_json::to_string(&doc)?;
    let doc_json: Value = serde_json::from_str(&serialized)?;
    assert_eq!(doc_json["info"]["version"], env!("CARGO_PKG_VERSION"));
    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    assert_eq!(paths.len(), 100);

    let mut actual_ops = BTreeSet::new();
    for (route, item) in paths {
        let obj = item.as_object().ok_or("path item must be an object")?;
        for method in HTTP_METHODS {
            if obj.contains_key(method) {
                actual_ops.insert((method.to_owned(), route.clone()));
            }
        }
    }
    let expected_ops: BTreeSet<(String, String)> = EXPECTED_OPERATIONS
        .iter()
        .map(|(m, p)| ((*m).to_owned(), (*p).to_owned()))
        .collect();
    assert_eq!(actual_ops.len(), 123);
    assert_eq!(actual_ops, expected_ops);

    let health_get = paths
        .get("/health")
        .and_then(|item| item.get("get"))
        .ok_or("missing GET /health")?;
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
fn openapi_refs_resolve_operation_ids_unique_and_params_match() -> TestResult {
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
            "dangling $ref target {target}: missing schema '{name}'"
        );
    }

    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    let mut op_ids = HashSet::new();
    for (route, item) in paths {
        let obj = item.as_object().ok_or("path item must be object")?;
        let placeholders = extract_placeholders(route);
        for method in HTTP_METHODS {
            if let Some(op) = obj.get(method) {
                let op_id = op["operationId"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| format!("missing operationId on {method} {route}"))?;
                assert!(
                    op_ids.insert(op_id.to_owned()),
                    "duplicate operationId '{op_id}' on {method} {route}"
                );
                let params = collect_operation_params(obj, op);
                assert_operation_path_params(route, method, &placeholders, &params)?;
            }
        }
    }
    assert_eq!(op_ids.len(), 123);
    Ok(())
}

#[test]
fn openapi_schemas_have_zero_float_money_fields() -> TestResult {
    let doc_json = serde_json::to_value(build_openapi_document())?;
    let schemas = doc_json["components"]["schemas"]
        .as_object()
        .ok_or("OpenAPI components.schemas missing")?;

    let mut violations = Vec::new();
    for (schema_name, schema_value) in schemas {
        audit_float_fields(schema_name, None, schema_value, &mut violations);
    }
    assert!(
        violations.is_empty(),
        "forbidden float/number schemas found: {violations:#?}"
    );
    for (schema_name, prop_name) in REPRESENTATIVE_INT64_MONEY_FIELDS {
        let prop = &schemas[schema_name]["properties"][prop_name];
        assert_eq!(
            prop["type"], "integer",
            "{schema_name}.{prop_name} must have type=integer, got {prop}"
        );
        assert_eq!(
            prop["format"], "int64",
            "{schema_name}.{prop_name} must have format=int64, got {prop}"
        );
    }
    Ok(())
}

#[test]
fn openapi_contract_file_matches_emitted_document() -> TestResult {
    let first = canonicalize(serde_json::to_value(build_openapi_document())?);
    let second = canonicalize(serde_json::to_value(build_openapi_document())?);
    let expected = format!("{}\n", serde_json::to_string_pretty(&first)?);
    assert_eq!(
        expected,
        format!("{}\n", serde_json::to_string_pretty(&second)?)
    );

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/finance/openapi.json");
    let actual = fs::read_to_string(&contract_path).map_err(|err| {
        format!(
            "failed to read OpenAPI contract at {}: {err}",
            contract_path.display()
        )
    })?;
    assert_eq!(actual, expected);
    Ok(())
}

struct MapIdentity {
    tokens: HashMap<String, Identity>,
}

#[async_trait]
impl IdentityPort for MapIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(self.tokens.get(access_token).cloned())
    }
}

#[derive(Default)]
struct NoopAudit {
    entries: Mutex<Vec<AuditLogEntry>>,
}

#[async_trait]
impl AuditLogClient for NoopAudit {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| AppError::internal("audit lock poisoned"))?;
        guard.push(entry);
        Ok(())
    }
}

struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

fn build_test_state(
    pool: PgPool,
    token: &str,
    perms: &[&str],
) -> Result<FinanceState, Box<dyn std::error::Error>> {
    let identity = Identity {
        user_id: Uuid::new_v4().to_string(),
        username: "finance-test@mts241.sch.id".to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|s| (*s).to_owned()).collect(),
    };
    let mut tokens = HashMap::new();
    tokens.insert(token.to_owned(), identity);

    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let identity_lookup = Arc::new(HttpIdentityLookup::new(
        client.clone(),
        "http://127.0.0.1:1",
    ));
    let student_lookup = Arc::new(HttpStudentLookup::new(
        client.clone(),
        "http://127.0.0.1:1",
        identity_lookup.clone(),
    ));
    Ok(FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(MapIdentity { tokens }),
        audit_log: Arc::new(NoopAudit::default()),
        storage: Arc::new(NoopStorage),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            "http://127.0.0.1:1",
        )),
        student_lookup,
        identity_lookup,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), "http://127.0.0.1:1")),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(client.clone(), None)),
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, None)),
    })
}

async fn send_request(
    router: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<&str>,
) -> Result<(StatusCode, String), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(bearer) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {bearer}"));
    }
    let req = if let Some(json_body) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json_body.to_owned()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = router.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let text = String::from_utf8(bytes.to_vec())?;
    Ok((status, text))
}

#[sqlx::test(migrations = "./migrations")]
async fn router_dispatches_static_routes_before_param_routes(pool: PgPool) -> TestResult {
    let token = "finance-route-token";
    let state = build_test_state(
        pool,
        token,
        &[
            "finance-bills.read",
            "finance-bills.create",
            "finance-journals.read",
            "finance-journals.manage",
            "finance-payments.read",
            "finance-payments.create",
            "finance-savings.read",
            "finance-savings.transact",
        ],
    )?;
    let router = build_router(state);

    let (health_status, _) = send_request(&router, Method::GET, "/health", None, None).await?;
    assert_eq!(health_status, StatusCode::OK);

    for get_uri in [
        "/finance-payments/deposits",
        "/finance-payments/deposits/unremitted",
        "/finance-payments/transfer-confirmations",
    ] {
        let (status, body) = send_request(&router, Method::GET, get_uri, Some(token), None).await?;
        assert_eq!(
            status,
            StatusCode::OK,
            "GET {get_uri} must match static route instead of {{id}}: {body}"
        );
    }

    for post_uri in [
        "/finance-bills/bulk-spp",
        "/finance-journals/opening-balance",
        "/finance-payments/deposits",
        "/finance-savings/deposit",
        "/finance-savings/withdraw",
    ] {
        let (status, body) =
            send_request(&router, Method::POST, post_uri, Some(token), Some("{}")).await?;
        assert!(
            status == StatusCode::UNPROCESSABLE_ENTITY || status == StatusCode::BAD_REQUEST,
            "POST {post_uri} must reach static handler (expected 400/422 on empty JSON, got {status}): {body}"
        );
    }

    let (bad_id_status, _) = send_request(
        &router,
        Method::GET,
        "/finance-bills/not-a-uuid",
        Some(token),
        None,
    )
    .await?;
    assert_eq!(bad_id_status, StatusCode::BAD_REQUEST);
    Ok(())
}
