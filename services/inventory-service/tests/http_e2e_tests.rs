use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chrono::Days;
use chrono_tz::Asia::Jakarta;
use inventory_service::app::build_router;
use inventory_service::state::InventoryState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::DEFAULT_BODY_LIMIT_BYTES;
use platform_core::service_client::ServiceClient;
use platform_core::time::today_jakarta;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "prov-inv-123";
const ALL_INVENTORY_PERMS: &[&str] = &[
    "inventory-reference-data.read",
    "inventory-reference-data.create",
    "inventory-reference-data.update",
    "inventory-reference-data.delete",
    "inventory-assets.read",
    "inventory-assets.create",
    "inventory-assets.update",
    "inventory-assets.delete",
    "inventory-loans.read",
    "inventory-loans.create",
    "inventory-loans.update",
    "inventory-approvals.read",
    "inventory-approvals.create",
    "inventory-approvals.update",
];

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let state = InventoryState {
        pool,
        tz: Jakarta,
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            PROV_TOKEN.to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            mock_uri,
            PROV_TOKEN.to_owned(),
            Duration::from_secs(3),
        )),
    };
    Ok(build_router(state))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, parsed))
}

async fn mount_identity(
    server: &MockServer,
    token: &str,
    user_id: Uuid,
    roles: &[&str],
    perms: &[&str],
) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "identifier": format!("{token}@mts241"),
                "sessionId": format!("sess-{token}"),
                "roles": roles,
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

fn find_id_by_code(list: &Value, code: &str) -> Result<String, Box<dyn std::error::Error>> {
    list.as_array()
        .ok_or("expected JSON array")?
        .iter()
        .find(|item| item["code"].as_str() == Some(code))
        .and_then(|item| item["id"].as_str())
        .map(ToOwned::to_owned)
        .ok_or_else(|| format!("missing code {code}").into())
}

fn require_str(val: &Value, field: &str) -> Result<String, Box<dyn std::error::Error>> {
    val[field]
        .as_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| format!("missing string field {field} in {val}").into())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_enforces_401_403_503_fail_closed_and_super_admin_break_glass(
    pool: PgPool,
) -> TestResult {
    let down = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&down)
        .await;
    let down_app = make_app(pool.clone(), &down.uri())?;

    let (st_health, _) = send_json(&down_app, Method::GET, "/health", None, None).await?;
    assert_eq!(st_health, StatusCode::OK);

    let (st_no_hdr, _) = send_json(
        &down_app,
        Method::GET,
        "/inventory/dashboard/assets",
        None,
        None,
    )
    .await?;
    assert_eq!(st_no_hdr, StatusCode::UNAUTHORIZED);

    let (st_503, _) = send_json(
        &down_app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("tok-down"),
        None,
    )
    .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);

    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": "tok-inactive" })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "active": false } })),
        )
        .mount(&mock)
        .await;
    mount_identity(
        &mock,
        "tok-limited",
        Uuid::new_v4(),
        &["STAFF"],
        &["inventory-loans.read"],
    )
    .await;
    mount_identity(&mock, "tok-super", Uuid::new_v4(), &["SUPER_ADMIN"], &[]).await;

    let app = make_app(pool, &mock.uri())?;
    let (st_401, _) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("tok-inactive"),
        None,
    )
    .await?;
    assert_eq!(st_401, StatusCode::UNAUTHORIZED);

    let (st_403, _) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("tok-limited"),
        None,
    )
    .await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_sa_assets, sa_assets) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("tok-super"),
        None,
    )
    .await?;
    assert_eq!(st_sa_assets, StatusCode::OK);
    assert_eq!(sa_assets["data"]["total"], 0);

    let (st_sa_loans, sa_loans) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/loans",
        Some("tok-super"),
        None,
    )
    .await?;
    assert_eq!(st_sa_loans, StatusCode::OK);
    assert_eq!(sa_loans["data"], json!({ "active": 0, "overdue": 0 }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn sub_routers_enforce_explicit_body_limit_413(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        "tok-limit",
        Uuid::new_v4(),
        &["STAFF"],
        ALL_INVENTORY_PERMS,
    )
    .await;
    let app = make_app(pool, &mock.uri())?;

    let pad = "a".repeat(DEFAULT_BODY_LIMIT_BYTES + 128);
    let oversized_json = format!(r#"{{"code":"BIG","name":"{pad}"}}"#);
    assert!(oversized_json.len() > DEFAULT_BODY_LIMIT_BYTES);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/inventory/categories")
                .header("authorization", "Bearer tok-limit")
                .header("content-type", "application/json")
                .header("content-length", oversized_json.len())
                .body(Body::from(oversized_json))?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn mutations_deliver_post_commit_audit_and_survive_audit_outage_503(
    pool: PgPool,
) -> TestResult {
    let actor_id = Uuid::new_v4();
    let ok_server = MockServer::start().await;
    mount_identity(
        &ok_server,
        "tok-admin",
        actor_id,
        &["STAFF"],
        ALL_INVENTORY_PERMS,
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_partial_json(json!({
            "userId": actor_id.to_string(),
            "action": "inventory_category.create",
            "resource": "inventory_category"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&ok_server)
        .await;

    let ok_app = make_app(pool.clone(), &ok_server.uri())?;
    let (st_cat, cat_body) = send_json(
        &ok_app,
        Method::POST,
        "/inventory/categories",
        Some("tok-admin"),
        Some(json!({
            "code": "AUD_CAT",
            "name": "Kategori Audit",
            "depreciationRatePercent": 12.5
        })),
    )
    .await?;
    assert_eq!(st_cat, StatusCode::CREATED);
    let cat_id = require_str(&cat_body["data"], "id")?;
    ok_server.verify().await;

    let (st_meta, meta_body) = send_json(
        &ok_app,
        Method::GET,
        "/inventory/metadata",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st_meta, StatusCode::OK);
    let cond_good = find_id_by_code(&meta_body["data"]["conditions"], "GOOD")?;
    let status_avail = find_id_by_code(&meta_body["data"]["statuses"], "AVAILABLE")?;

    let outage_server = MockServer::start().await;
    mount_identity(
        &outage_server,
        "tok-admin",
        actor_id,
        &["STAFF"],
        ALL_INVENTORY_PERMS,
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(503))
        .expect(2)
        .mount(&outage_server)
        .await;

    let outage_app = make_app(pool, &outage_server.uri())?;
    let (st_loc, loc_body) = send_json(
        &outage_app,
        Method::POST,
        "/inventory/locations",
        Some("tok-admin"),
        Some(json!({ "code": "AUD_LOC", "name": "Ruang Audit" })),
    )
    .await?;
    assert_eq!(st_loc, StatusCode::CREATED);
    let loc_id = require_str(&loc_body["data"], "id")?;

    let (st_asset, asset_body) = send_json(
        &outage_app,
        Method::POST,
        "/inventory/assets",
        Some("tok-admin"),
        Some(json!({
            "name": "Proyektor Audit",
            "quantity": 1,
            "categoryId": cat_id,
            "purchaseDate": "2026-06-01",
            "purchasePrice": 4_500_000,
            "locationId": loc_id,
            "statusId": status_avail,
            "conditionId": cond_good
        })),
    )
    .await?;
    assert_eq!(st_asset, StatusCode::CREATED);
    let asset_id = require_str(&asset_body["data"], "id")?;

    let (st_get, _) = send_json(
        &outage_app,
        Method::GET,
        &format!("/inventory/assets/{asset_id}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    outage_server.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn end_to_end_http_lifecycle_covers_reference_assets_workflows_approvals_loans_return_and_dashboard(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    mount_identity(
        &server,
        "requester",
        Uuid::new_v4(),
        &["STAFF"],
        ALL_INVENTORY_PERMS,
    )
    .await;
    mount_identity(
        &server,
        "approver1",
        Uuid::new_v4(),
        &["STAFF"],
        ALL_INVENTORY_PERMS,
    )
    .await;
    mount_identity(
        &server,
        "approver2",
        Uuid::new_v4(),
        &["STAFF"],
        ALL_INVENTORY_PERMS,
    )
    .await;
    mount_identity(
        &server,
        "role-reader",
        Uuid::new_v4(),
        &["STAFF"],
        &["roles.read"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;

    let app = make_app(pool, &server.uri())?;

    let (st_meta, meta) = send_json(
        &app,
        Method::GET,
        "/inventory/metadata",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_meta, StatusCode::OK);
    let cond_good = find_id_by_code(&meta["data"]["conditions"], "GOOD")?;
    let cond_minor = find_id_by_code(&meta["data"]["conditions"], "MINOR_DAMAGE")?;
    let status_avail = find_id_by_code(&meta["data"]["statuses"], "AVAILABLE")?;

    let (st_cat, cat) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("requester"),
        Some(json!({ "code": "E2E_CAT", "name": "Kategori E2E", "depreciationRatePercent": 10.0 })),
    )
    .await?;
    assert_eq!(st_cat, StatusCode::CREATED);
    let cat_id = require_str(&cat["data"], "id")?;

    let (st_tmp_cat, tmp_cat) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("requester"),
        Some(json!({ "code": "E2E_TMP", "name": "Kategori Sementara" })),
    )
    .await?;
    assert_eq!(st_tmp_cat, StatusCode::CREATED);
    let tmp_cat_id = require_str(&tmp_cat["data"], "id")?;

    let (st_loc, loc) = send_json(
        &app,
        Method::POST,
        "/inventory/locations",
        Some("requester"),
        Some(json!({ "code": "E2E_LOC", "name": "Lab Komputer E2E", "building": "Gedung A" })),
    )
    .await?;
    assert_eq!(st_loc, StatusCode::CREATED);
    let loc_id = require_str(&loc["data"], "id")?;

    let (st_asset, asset) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("requester"),
        Some(json!({
            "name": "Laptop E2E",
            "quantity": 1,
            "categoryId": cat_id,
            "purchaseDate": "2026-03-01",
            "purchasePrice": 9_000_000,
            "locationId": loc_id,
            "statusId": status_avail,
            "conditionId": cond_good
        })),
    )
    .await?;
    assert_eq!(st_asset, StatusCode::CREATED);
    let asset_id = require_str(&asset["data"], "id")?;

    let (st_add, added) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/assets/{asset_id}/units"),
        Some("requester"),
        Some(json!({
            "quantity": 1,
            "conditionId": cond_good,
            "statusId": status_avail,
            "locationId": loc_id
        })),
    )
    .await?;
    assert_eq!(st_add, StatusCode::CREATED);
    assert_eq!(
        added["data"].as_array().ok_or("missing added units")?.len(),
        2
    );

    let (st_units, units) = send_json(
        &app,
        Method::GET,
        "/inventory/asset-units?lendable=true",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_units, StatusCode::OK);
    let unit_rows = units["data"].as_array().ok_or("missing lendable units")?;
    assert_eq!(unit_rows.len(), 2);
    let unit1_id = require_str(&unit_rows[0], "id")?;
    let unit2_id = require_str(&unit_rows[1], "id")?;

    let (st_wf, _) = send_json(
        &app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur E2E 2 Tahap",
            "targetEntity": "InventoryLoan",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "INV_L1", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "INV_L2", "isMandatory": true }
            ]
        })),
    )
    .await?;
    assert_eq!(st_wf, StatusCode::CREATED);

    let (st_usage, usage) = send_json(
        &app,
        Method::GET,
        "/inventory/workflows/role-usage",
        Some("role-reader"),
        None,
    )
    .await?;
    assert_eq!(st_usage, StatusCode::OK);
    assert_eq!(
        usage["data"],
        json!([
            { "roleCode": "INV_L1", "steps": 1, "workflows": ["Alur E2E 2 Tahap"] },
            { "roleCode": "INV_L2", "steps": 1, "workflows": ["Alur E2E 2 Tahap"] }
        ])
    );

    let yesterday = today_jakarta(Jakarta)
        .checked_sub_days(Days::new(1))
        .ok_or("yesterday overflow")?;
    let (st_loan, loan) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("requester"),
        Some(json!({
            "expectedReturnDate": yesterday.to_string(),
            "purpose": "Pengujian E2E lengkap",
            "unitIds": [unit1_id]
        })),
    )
    .await?;
    assert_eq!(st_loan, StatusCode::CREATED);
    let loan_id = require_str(&loan["data"], "id")?;
    let instance_id = require_str(&loan["data"], "workflowInstanceId")?;

    let (st_q1, q1) = send_json(
        &app,
        Method::GET,
        "/inventory/approvals?roleCode=INV_L1",
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_q1, StatusCode::OK);
    assert_eq!(q1["data"].as_array().ok_or("missing q1")?.len(), 1);
    assert_eq!(q1["data"][0]["id"], instance_id);

    let (st_self, _) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("requester"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_self, StatusCode::FORBIDDEN);

    let (st_a1, a1) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE", "note": "Tahap 1 OK" })),
    )
    .await?;
    assert_eq!(st_a1, StatusCode::OK);
    assert_eq!(a1["data"]["action"], "APPROVE_STEP");
    assert_eq!(a1["data"]["nextStepSequence"], 2);

    let (st_dup_actor, _) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_dup_actor, StatusCode::FORBIDDEN);

    let (st_q2, q2) = send_json(
        &app,
        Method::GET,
        "/inventory/approvals?roleCode=INV_L2",
        Some("approver2"),
        None,
    )
    .await?;
    assert_eq!(st_q2, StatusCode::OK);
    assert_eq!(q2["data"].as_array().ok_or("missing q2")?.len(), 1);

    let (st_a2, a2) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver2"),
        Some(json!({ "action": "APPROVE", "note": "Tahap 2 OK" })),
    )
    .await?;
    assert_eq!(st_a2, StatusCode::OK);
    assert_eq!(a2["data"]["action"], "APPROVE_FINAL");

    let (st_da1, da1) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_da1, StatusCode::OK);
    assert_eq!(
        da1["data"],
        json!({
            "total": 2,
            "byStatus": [
                { "name": "Available", "total": 1 },
                { "name": "Loaned", "total": 1 }
            ],
            "byCondition": [
                { "name": "Baik", "total": 2 }
            ]
        })
    );

    let (st_dl1, dl1) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/loans",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_dl1, StatusCode::OK);
    assert_eq!(dl1["data"], json!({ "active": 1, "overdue": 1 }));

    let (st_ret, ret) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{loan_id}/return"),
        Some("approver1"),
        Some(json!({
            "items": [{
                "unitId": unit1_id,
                "returnedConditionId": cond_minor,
                "notes": "Casing lecet ringan"
            }]
        })),
    )
    .await?;
    assert_eq!(st_ret, StatusCode::OK);
    assert_eq!(ret["data"]["status"]["systemKey"], "LOAN_RETURNED");

    let (st_da2, da2) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_da2, StatusCode::OK);
    assert_eq!(
        da2["data"],
        json!({
            "total": 2,
            "byStatus": [{ "name": "Available", "total": 2 }],
            "byCondition": [
                { "name": "Baik", "total": 1 },
                { "name": "Rusak Ringan", "total": 1 }
            ]
        })
    );

    let (st_dl2, dl2) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/loans",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_dl2, StatusCode::OK);
    assert_eq!(dl2["data"], json!({ "active": 0, "overdue": 0 }));

    let (st_hist, hist) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/histories?unitId={unit1_id}"),
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_hist, StatusCode::OK);
    let hist_codes: Vec<&str> = hist["data"]
        .as_array()
        .ok_or("missing histories")?
        .iter()
        .filter_map(|h| h["transactionType"]["code"].as_str())
        .collect();
    assert_eq!(hist_codes.len(), 2);
    assert!(hist_codes.contains(&"TX-LOAN-OUT"));
    assert!(hist_codes.contains(&"TX-LOAN-IN"));

    let (st_del_u2, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/asset-units/{unit2_id}"),
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_del_u2, StatusCode::NO_CONTENT);

    let (st_del_asset, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/assets/{asset_id}"),
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_del_asset, StatusCode::NO_CONTENT);

    let (st_del_cat, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/categories/{tmp_cat_id}"),
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_del_cat, StatusCode::NO_CONTENT);

    let (st_da3, da3) = send_json(
        &app,
        Method::GET,
        "/inventory/dashboard/assets",
        Some("requester"),
        None,
    )
    .await?;
    assert_eq!(st_da3, StatusCode::OK);
    assert_eq!(
        da3["data"],
        json!({ "total": 0, "byStatus": [], "byCondition": [] })
    );
    Ok(())
}
