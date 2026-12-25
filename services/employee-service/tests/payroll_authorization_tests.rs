use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use employee_service::app::build_router;
use employee_service::clients::academic_lookup::HttpAcademicLookup;
use employee_service::clients::account_provisioning::HttpAccountProvisioning;
use employee_service::clients::presence_lookup::HttpPresenceLookup;
use employee_service::state::EmployeeState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::password::PasswordHasher;
use platform_core::profiles::{FullProfile, ProfileBatchClient};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct RouteCase {
    method: Method,
    path: String,
    permission: &'static str,
    audit_denied: bool,
    resource_id: Option<String>,
    has_body: bool,
}

const ROUTE_SPECS: &[(&str, &str, &str, bool, bool, bool)] = &[
    (
        "GET",
        "/payroll/components",
        "payroll-components.read",
        false,
        false,
        false,
    ),
    (
        "POST",
        "/payroll/components",
        "payroll-components.create",
        false,
        false,
        true,
    ),
    (
        "PATCH",
        "/payroll/components/{id}",
        "payroll-components.update",
        false,
        true,
        true,
    ),
    (
        "DELETE",
        "/payroll/components/{id}",
        "payroll-components.delete",
        false,
        true,
        false,
    ),
    (
        "GET",
        "/payroll/assignments",
        "payroll-salaries.read",
        false,
        false,
        false,
    ),
    (
        "GET",
        "/payroll/assignments/by-user/{id}",
        "payroll-salaries.read",
        false,
        true,
        false,
    ),
    (
        "POST",
        "/payroll/assignments",
        "payroll-salaries.update",
        false,
        false,
        true,
    ),
    (
        "DELETE",
        "/payroll/assignments/{id}",
        "payroll-salaries.update",
        false,
        true,
        false,
    ),
    (
        "GET",
        "/payroll/runs",
        "payroll-runs.read",
        true,
        false,
        false,
    ),
    (
        "GET",
        "/payroll/runs/{id}",
        "payroll-runs.read",
        true,
        true,
        false,
    ),
    (
        "POST",
        "/payroll/runs",
        "payroll-runs.create",
        true,
        false,
        true,
    ),
    (
        "POST",
        "/payroll/runs/{id}/recalculate",
        "payroll-runs.update",
        true,
        true,
        true,
    ),
    (
        "POST",
        "/payroll/runs/{id}/submit",
        "payroll-runs.update",
        true,
        true,
        true,
    ),
    (
        "POST",
        "/payroll/runs/{id}/approve",
        "payroll-runs.approve",
        true,
        true,
        true,
    ),
    (
        "GET",
        "/payroll/runs/{id}/payslips",
        "payroll-payslips.read",
        true,
        true,
        false,
    ),
    (
        "GET",
        "/payroll/payslips/me",
        "payroll-payslips.read-own",
        true,
        false,
        false,
    ),
    (
        "GET",
        "/payroll/payslips/me/latest-period",
        "payroll-payslips.read-own",
        true,
        false,
        false,
    ),
    (
        "GET",
        "/payroll/payslips/{id}",
        "payroll-payslips.read",
        true,
        true,
        false,
    ),
];

fn route_cases(target_id: Uuid) -> Result<Vec<RouteCase>, Box<dyn std::error::Error>> {
    let id = target_id.to_string();
    ROUTE_SPECS
        .iter()
        .map(|&(m, tpl, permission, audit_denied, has_id, has_body)| {
            Ok(RouteCase {
                method: Method::from_bytes(m.as_bytes())?,
                path: tpl.replace("{id}", &id),
                permission,
                audit_denied,
                resource_id: has_id.then(|| id.clone()),
                has_body,
            })
        })
        .collect()
}

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = EmployeeState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-123".to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            ServiceClient::new(http, "prov-123".to_owned(), Duration::from_secs(3)),
            mock_uri,
        )),
        profile_lookup: Arc::new(ProfileBatchClient::<FullProfile>::with_max_entries(
            client.clone(),
            mock_uri.to_owned(),
            Duration::ZERO,
            0,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri)),
        presence_lookup: Arc::new(HttpPresenceLookup::new(client, mock_uri)),
    };
    Ok(build_router(state))
}

async fn mount_audit_and_profiles(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": { "ok": true } })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(server)
        .await;
}

async fn mount_token_identity(
    server: &MockServer,
    token: &str,
    actor_id: Uuid,
    roles: &[&str],
    perms: &[&str],
) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_partial_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": actor_id.to_string(),
                "username": "auth-tester@mts241",
                "sessionId": "sess-auth",
                "roles": roles,
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn send_request(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"));
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn audit_requests(server: &MockServer) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let received = server
        .received_requests()
        .await
        .ok_or("wiremock request recording disabled")?;
    let mut out = Vec::new();
    for req in received {
        if req.url.path() == "/audit-logs" && req.method.as_str() == "POST" {
            out.push(serde_json::from_slice(&req.body)?);
        }
    }
    Ok(out)
}

fn assert_denied_audit_delta(
    audits: &[Value],
    seen: &mut usize,
    actor_id: Uuid,
    case: &RouteCase,
    label: &str,
) -> TestResult {
    if !case.audit_denied {
        assert_eq!(audits.len(), *seen, "{label}: unexpected audit");
        return Ok(());
    }
    assert_eq!(audits.len(), *seen + 1, "{label}: missing denied audit");
    let entry = audits.last().ok_or("missing denied audit entry")?;
    assert_eq!(entry["action"], "payroll-payslips.read-denied");
    assert_eq!(entry["resource"], "payroll-payslips");
    assert_eq!(entry["userId"], actor_id.to_string());
    let expected_res = case
        .resource_id
        .as_ref()
        .map_or(Value::Null, |v| Value::String(v.clone()));
    assert_eq!(entry["resourceId"], expected_res);
    assert_eq!(entry["metadata"]["path"], case.path);
    assert_eq!(entry["metadata"]["method"], case.method.as_str());
    *seen = audits.len();
    Ok(())
}

async fn assert_all_denied_with_audit(pool: PgPool, roles: &[&str], label: &str) -> TestResult {
    let mock = MockServer::start().await;
    let actor_id = Uuid::new_v4();
    let target_id = Uuid::new_v4();
    mount_audit_and_profiles(&mock).await;
    mount_token_identity(&mock, "deny-tok", actor_id, roles, &[]).await;
    let app = make_app(pool, &mock.uri())?;
    let cases = route_cases(target_id)?;
    assert_eq!(cases.len(), 18);

    let mut seen_audits = 0_usize;
    for case in &cases {
        let payload = case.has_body.then(|| json!({}));
        let (status, _) =
            send_request(&app, case.method.clone(), &case.path, "deny-tok", payload).await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{label}: {}", case.path);
        let audits = audit_requests(&mock).await?;
        assert_denied_audit_delta(&audits, &mut seen_audits, actor_id, case, label)?;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_without_explicit_permission_gets_403_and_denied_audit(pool: PgPool) -> TestResult {
    assert_all_denied_with_audit(pool, &["ADMIN"], "ADMIN-without-perm").await
}

#[sqlx::test(migrations = "./migrations")]
async fn empty_roles_and_permissions_get_403_and_denied_audit(pool: PgPool) -> TestResult {
    assert_all_denied_with_audit(pool, &[], "empty-roles").await
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_with_exact_permission_is_admitted_on_all_18_routes(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let actor_id = Uuid::new_v4();
    let target_id = Uuid::new_v4();
    mount_audit_and_profiles(&mock).await;
    let cases = route_cases(target_id)?;
    for (idx, case) in cases.iter().enumerate() {
        let token = format!("perm-tok-{idx}");
        mount_token_identity(&mock, &token, actor_id, &["ADMIN"], &[case.permission]).await;
    }
    let app = make_app(pool, &mock.uri())?;

    for (idx, case) in cases.iter().enumerate() {
        let token = format!("perm-tok-{idx}");
        let payload = case.has_body.then(|| json!({}));
        let (status, body) =
            send_request(&app, case.method.clone(), &case.path, &token, payload).await?;
        assert_ne!(
            status,
            StatusCode::FORBIDDEN,
            "ADMIN with {} should not get 403 on {} {}: {body}",
            case.permission,
            case.method,
            case.path
        );
        assert_ne!(
            status,
            StatusCode::UNAUTHORIZED,
            "ADMIN with {} should not get 401 on {} {}",
            case.permission,
            case.method,
            case.path
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn super_admin_without_explicit_permission_is_admitted_on_all_18_routes(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let actor_id = Uuid::new_v4();
    let target_id = Uuid::new_v4();
    mount_audit_and_profiles(&mock).await;
    mount_token_identity(&mock, "sa-tok", actor_id, &["SUPER_ADMIN"], &[]).await;
    let app = make_app(pool, &mock.uri())?;

    for case in &route_cases(target_id)? {
        let payload = case.has_body.then(|| json!({}));
        let (status, body) =
            send_request(&app, case.method.clone(), &case.path, "sa-tok", payload).await?;
        assert_ne!(
            status,
            StatusCode::FORBIDDEN,
            "SUPER_ADMIN should not get 403 on {} {}: {body}",
            case.method,
            case.path
        );
        assert_ne!(
            status,
            StatusCode::UNAUTHORIZED,
            "SUPER_ADMIN should not get 401 on {} {}",
            case.method,
            case.path
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn maker_checker_self_approval_returns_403_and_writes_denied_audit(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let creator_id = Uuid::new_v4();
    mount_audit_and_profiles(&mock).await;
    mount_token_identity(
        &mock,
        "creator-approver",
        creator_id,
        &["ADMIN"],
        &["payroll-runs.approve"],
    )
    .await;
    mount_token_identity(&mock, "creator-sa", creator_id, &["SUPER_ADMIN"], &[]).await;

    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO payroll_runs (year, month, kind, sequence, status, created_by_id, submitted_by_id, submitted_at) \
         VALUES (2026, 7, 'ORIGINAL', 1, 'SUBMITTED', $1, $1, now()) \
         RETURNING id",
    )
    .bind(creator_id)
    .fetch_one(&pool)
    .await?;

    let app = make_app(pool, &mock.uri())?;
    let approve_path = format!("/payroll/runs/{run_id}/approve");
    for token in ["creator-approver", "creator-sa"] {
        let (status, body) =
            send_request(&app, Method::POST, &approve_path, token, Some(json!({}))).await?;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "expected 403 self-approval for {token}: {body}"
        );
    }

    let audits = audit_requests(&mock).await?;
    assert_eq!(audits.len(), 2);
    for entry in &audits {
        assert_eq!(entry["action"], "payroll-payslips.read-denied");
        assert_eq!(entry["resource"], "payroll-payslips");
        assert_eq!(entry["userId"], creator_id.to_string());
        assert_eq!(entry["resourceId"], run_id.to_string());
        assert_eq!(entry["metadata"]["path"], approve_path);
        assert_eq!(entry["metadata"]["method"], "POST");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn denied_audit_omits_non_uuid_resource_id_while_preserving_raw_path(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let actor_id = Uuid::new_v4();
    mount_audit_and_profiles(&mock).await;
    mount_token_identity(&mock, "deny-tok", actor_id, &[], &[]).await;
    let app = make_app(pool, &mock.uri())?;

    let (status, _) = send_request(
        &app,
        Method::GET,
        "/payroll/payslips/not-a-uuid",
        "deny-tok",
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let audits = audit_requests(&mock).await?;
    assert_eq!(audits.len(), 1);
    let entry = &audits[0];
    assert_eq!(entry["action"], "payroll-payslips.read-denied");
    assert_eq!(entry["resource"], "payroll-payslips");
    assert_eq!(entry["userId"], actor_id.to_string());
    assert_eq!(entry["resourceId"], Value::Null);
    assert_eq!(entry["metadata"]["path"], "/payroll/payslips/not-a-uuid");
    assert_eq!(entry["metadata"]["method"], "GET");
    Ok(())
}
