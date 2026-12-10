use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chrono_tz::Asia::Jakarta;
use inventory_service::app::build_router;
use inventory_service::openapi::build_openapi_document;
use inventory_service::state::InventoryState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::middleware::DEFAULT_BODY_LIMIT_BYTES;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const AVAILABLE_STATUS_ID: &str = "10000000-0000-0000-0000-000000000001";
const LOAN_PENDING_STATUS_ID: &str = "10000000-0000-0000-0000-000000000002";
const LOAN_APPROVED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000003";
const LOANED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000004";
const LOAN_REJECTED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000006";
const APPROVE_ACTION_ID: &str = "00000000-0000-0000-0000-000000000001";
const REJECT_ACTION_ID: &str = "00000000-0000-0000-0000-000000000002";

const FULL_PERMS: &[&str] = &[
    "roles.read",
    "inventory-approvals.read",
    "inventory-approvals.create",
    "inventory-approvals.update",
    "inventory-loans.read",
    "inventory-loans.create",
    "inventory-loans.update",
];

struct ActorSpec {
    user_id: Uuid,
    permissions: Vec<String>,
}

struct MultiIdentity {
    tokens: HashMap<String, ActorSpec>,
}

#[async_trait]
impl IdentityPort for MultiIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let Some(actor) = self.tokens.get(access_token) else {
            return Ok(None);
        };
        Ok(Some(Identity {
            user_id: actor.user_id.to_string(),
            identifier: format!("user-{}@mts241", actor.user_id),
            session_id: "sess-approvals".to_owned(),
            roles: vec![],
            permissions: actor.permissions.clone(),
        }))
    }
}

#[derive(Default)]
struct FakeAuditLog {
    entries: Mutex<Vec<AuditLogEntry>>,
}

#[async_trait]
impl AuditLogClient for FakeAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.entries.lock().await.push(entry);
        Ok(())
    }
}

struct TestHarness {
    app: Router,
    audit: Arc<FakeAuditLog>,
    requester_id: Uuid,
    approver1_id: Uuid,
    approver2_id: Uuid,
}

fn make_actor(user_id: Uuid, perms: &[&str]) -> ActorSpec {
    ActorSpec {
        user_id,
        permissions: perms.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn make_harness(pool: PgPool) -> TestHarness {
    let requester_id = Uuid::new_v4();
    let approver1_id = Uuid::new_v4();
    let approver2_id = Uuid::new_v4();
    let tokens = HashMap::from([
        ("requester".to_owned(), make_actor(requester_id, FULL_PERMS)),
        ("approver1".to_owned(), make_actor(approver1_id, FULL_PERMS)),
        ("approver2".to_owned(), make_actor(approver2_id, FULL_PERMS)),
        (
            "role-reader".to_owned(),
            make_actor(Uuid::new_v4(), &["roles.read"]),
        ),
        (
            "read-only".to_owned(),
            make_actor(Uuid::new_v4(), &["inventory-approvals.read"]),
        ),
    ]);
    let audit = Arc::new(FakeAuditLog::default());
    let state = InventoryState {
        pool,
        tz: Jakarta,
        identity: Arc::new(MultiIdentity { tokens }),
        audit_log: audit.clone(),
    };
    TestHarness {
        app: build_router(state),
        audit,
        requester_id,
        approver1_id,
        approver2_id,
    }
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
    let parsed: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, parsed))
}

fn parse_uuid_field(val: &Value, field: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = val[field]
        .as_str()
        .ok_or_else(|| format!("missing string {field} in {val}"))?;
    Ok(Uuid::parse_str(raw)?)
}

async fn load_seed_refs(pool: &PgPool) -> Result<(Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_categories WHERE code = 'ELECTRONICS'")
            .fetch_one(pool)
            .await?;
    let condition_good: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'GOOD'")
            .fetch_one(pool)
            .await?;
    let location_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_locations (code, name)
         VALUES ('GUDANG-APPR', 'Gudang Persetujuan')
         ON CONFLICT (code) DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    Ok((category_id, condition_good, location_id))
}

async fn seed_asset_with_units(
    pool: &PgPool,
    asset_number: &str,
    unit_count: usize,
) -> Result<Vec<Uuid>, Box<dyn std::error::Error>> {
    let (category_id, condition_good, location_id) = load_seed_refs(pool).await?;
    let avail_status = Uuid::parse_str(AVAILABLE_STATUS_ID)?;
    let count_i32 = i32::try_from(unit_count)?;
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_assets (
             asset_number, name, category_id, purchase_date, purchase_price, next_unit_seq
         ) VALUES ($1, 'Laptop Persetujuan', $2, '2026-01-10', 8000000, $3)
         RETURNING id",
    )
    .bind(asset_number)
    .bind(category_id)
    .bind(count_i32)
    .fetch_one(pool)
    .await?;

    let mut unit_ids = Vec::with_capacity(unit_count);
    for seq in 1..=count_i32 {
        let unit_no = format!("{asset_number}-{seq:02}");
        let unit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO inventory_asset_units (
                 asset_id, unit_number, barcode, current_book_value,
                 condition_id, status_id, location_id
             ) VALUES ($1, $2, $2, 8000000, $3, $4, $5)
             RETURNING id",
        )
        .bind(asset_id)
        .bind(&unit_no)
        .bind(condition_good)
        .bind(avail_status)
        .bind(location_id)
        .fetch_one(pool)
        .await?;
        unit_ids.push(unit_id);
    }
    Ok(unit_ids)
}

async fn create_pending_loan(
    app: &Router,
    unit_ids: &[Uuid],
    purpose: &str,
) -> Result<(Uuid, Uuid, String), Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/inventory/loans",
        Some("requester"),
        Some(json!({
            "expectedReturnDate": "2026-12-28",
            "purpose": purpose,
            "unitIds": unit_ids
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "create loan failed: {body}");
    let loan_id = parse_uuid_field(&body["data"], "id")?;
    let instance_id = parse_uuid_field(&body["data"], "workflowInstanceId")?;
    let loan_number = body["data"]["loanNumber"]
        .as_str()
        .ok_or("missing loanNumber")?
        .to_owned();
    Ok((loan_id, instance_id, loan_number))
}

#[sqlx::test(migrations = "./migrations")]
async fn create_workflow_deactivates_previous_active_and_role_usage_ignores_inactive(
    pool: PgPool,
) -> TestResult {
    let h = make_harness(pool);

    let (st_bad, body_bad) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Tidak Valid",
            "targetEntity": "InventoryLoan",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "APPROVER_L2", "isMandatory": false },
                { "stepSequence": 3, "approverRoleCode": "APPROVER_L3", "isMandatory": true }
            ]
        })),
    )
    .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);
    assert_eq!(body_bad["code"], "INVALID_WORKFLOW_STEPS");

    let (st_a, body_a) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Pinjaman A",
            "targetEntity": "InventoryLoan",
            "description": "Versi awal",
            "steps": [
                { "stepSequence": 2, "approverRoleCode": " approver_l2 ", "isMandatory": false },
                { "stepSequence": 1, "approverRoleCode": "approver_l1", "isMandatory": true }
            ]
        })),
    )
    .await?;
    assert_eq!(st_a, StatusCode::CREATED);
    let wf_a_id = parse_uuid_field(&body_a["data"], "id")?;
    assert_eq!(body_a["data"]["isActive"], true);
    assert_eq!(body_a["data"]["steps"][0]["stepSequence"], 1);
    assert_eq!(
        body_a["data"]["steps"][0]["approverRoleCode"],
        "APPROVER_L1"
    );
    assert_eq!(body_a["data"]["steps"][1]["stepSequence"], 2);
    assert_eq!(
        body_a["data"]["steps"][1]["approverRoleCode"],
        "APPROVER_L2"
    );

    let (st_dup, body_dup) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Pinjaman A",
            "targetEntity": "InventoryLoan",
            "steps": [{ "stepSequence": 1, "approverRoleCode": "APPROVER_L9", "isMandatory": true }]
        })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    assert_eq!(body_dup["code"], "DUPLICATE_RECORD");

    let (st_a_still, body_a_still) = send_json(
        &h.app,
        Method::GET,
        &format!("/inventory/workflows/{wf_a_id}"),
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_a_still, StatusCode::OK);
    assert_eq!(body_a_still["data"]["isActive"], true);

    let (st_b, body_b) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Pinjaman B",
            "targetEntity": "InventoryLoan",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "APPROVER_L2", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "APPROVER_L3", "isMandatory": false }
            ]
        })),
    )
    .await?;
    assert_eq!(st_b, StatusCode::CREATED);
    let wf_b_id = parse_uuid_field(&body_b["data"], "id")?;
    assert_eq!(body_b["data"]["isActive"], true);

    let (st_c, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Mutasi C",
            "targetEntity": "InventoryTransfer",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "APPROVER_L2", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "APPROVER_L2", "isMandatory": false }
            ]
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);

    let (st_a_after, body_a_after) = send_json(
        &h.app,
        Method::GET,
        &format!("/inventory/workflows/{wf_a_id}"),
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_a_after, StatusCode::OK);
    assert_eq!(body_a_after["data"]["isActive"], false);

    let (st_list, body_list) = send_json(
        &h.app,
        Method::GET,
        "/inventory/workflows",
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    let list_names: Vec<&str> = body_list["data"]
        .as_array()
        .ok_or("missing workflows list")?
        .iter()
        .filter_map(|w| w["name"].as_str())
        .collect();
    assert_eq!(
        list_names,
        vec!["Alur Mutasi C", "Alur Pinjaman A", "Alur Pinjaman B"]
    );

    let (st_usage, body_usage) = send_json(
        &h.app,
        Method::GET,
        "/inventory/workflows/role-usage",
        Some("role-reader"),
        None,
    )
    .await?;
    assert_eq!(st_usage, StatusCode::OK);
    assert_eq!(
        body_usage["data"],
        json!([
            {
                "roleCode": "APPROVER_L2",
                "steps": 3,
                "workflows": ["Alur Mutasi C", "Alur Pinjaman B"]
            },
            {
                "roleCode": "APPROVER_L3",
                "steps": 1,
                "workflows": ["Alur Pinjaman B"]
            }
        ])
    );

    let entries = h.audit.entries.lock().await;
    assert!(entries.iter().any(|e| {
        e.action == "inventory_workflow.create"
            && e.resource == "inventory_workflow"
            && e.resource_id.as_deref() == Some(&wf_b_id.to_string())
            && e.user_id.as_deref() == Some(&h.approver1_id.to_string())
    }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_pending_hydrates_loan_details_and_filters_by_role_code(pool: PgPool) -> TestResult {
    let unit_ids = seed_asset_with_units(&pool, "AST-PEND-001", 2).await?;
    let h = make_harness(pool);

    let (st_wf, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Antrean",
            "targetEntity": "InventoryLoan",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "APPROVER_L2", "isMandatory": true }
            ]
        })),
    )
    .await?;
    assert_eq!(st_wf, StatusCode::CREATED);

    let (loan_id, instance_id, loan_number) =
        create_pending_loan(&h.app, &unit_ids, "Peminjaman praktikum").await?;

    let (st_all, body_all) = send_json(
        &h.app,
        Method::GET,
        "/inventory/approvals",
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_all, StatusCode::OK);
    let items = body_all["data"].as_array().ok_or("missing pending list")?;
    assert_eq!(items.len(), 1);
    let pending = &items[0];
    assert_eq!(pending["id"], instance_id.to_string());
    assert_eq!(pending["referenceId"], loan_id.to_string());
    assert_eq!(pending["statusId"], LOAN_PENDING_STATUS_ID);
    assert_eq!(pending["currentStepSequence"], 1);
    assert_eq!(pending["workflow"]["name"], "Alur Antrean");
    assert_eq!(
        pending["workflow"]["steps"]
            .as_array()
            .ok_or("missing steps")?
            .len(),
        2
    );
    assert_eq!(pending["logs"], json!([]));
    assert_eq!(pending["details"]["id"], loan_id.to_string());
    assert_eq!(pending["details"]["loanNumber"], loan_number);
    assert_eq!(pending["details"]["purpose"], "Peminjaman praktikum");
    assert_eq!(pending["details"]["expectedReturnDate"], "2026-12-28");
    let detail_items = pending["details"]["items"]
        .as_array()
        .ok_or("missing detail items")?;
    assert_eq!(detail_items.len(), 2);
    assert_eq!(
        detail_items[0]["unit"]["asset"]["name"],
        "Laptop Persetujuan"
    );

    let (st_l1, body_l1) = send_json(
        &h.app,
        Method::GET,
        "/inventory/approvals?roleCode=%20approver_l1%20",
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_l1, StatusCode::OK);
    assert_eq!(
        body_l1["data"].as_array().ok_or("missing l1 data")?.len(),
        1
    );

    let (st_l2, body_l2) = send_json(
        &h.app,
        Method::GET,
        "/inventory/approvals?roleCode=APPROVER_L2",
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_l2, StatusCode::OK);
    assert_eq!(
        body_l2["data"].as_array().ok_or("missing l2 data")?.len(),
        0
    );

    let (st_fwd, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE", "note": "Lanjut ke tahap dua" })),
    )
    .await?;
    assert_eq!(st_fwd, StatusCode::OK);

    let (st_l2_after, body_l2_after) = send_json(
        &h.app,
        Method::GET,
        "/inventory/approvals?roleCode=APPROVER_L2",
        Some("approver2"),
        None,
    )
    .await?;
    assert_eq!(st_l2_after, StatusCode::OK);
    let after_items = body_l2_after["data"].as_array().ok_or("missing l2 after")?;
    assert_eq!(after_items.len(), 1);
    assert_eq!(after_items[0]["currentStepSequence"], 2);
    assert_eq!(
        after_items[0]["logs"]
            .as_array()
            .ok_or("missing logs")?
            .len(),
        1
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn optional_two_step_completes_early_or_forwards_and_enforces_separation_of_duties(
    pool: PgPool,
) -> TestResult {
    let units_1 = seed_asset_with_units(&pool, "AST-OPT-001", 1).await?;
    let units_2 = seed_asset_with_units(&pool, "AST-OPT-002", 1).await?;
    let h = make_harness(pool.clone());

    let (st_wf, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Opsional 2 Tahap",
            "targetEntity": "InventoryLoan",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "APPROVER_L2", "isMandatory": false }
            ]
        })),
    )
    .await?;
    assert_eq!(st_wf, StatusCode::CREATED);

    let (loan1_id, inst1_id, loan1_number) =
        create_pending_loan(&h.app, &units_1, "Uji selesai awal").await?;

    let (st_self, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{inst1_id}/action"),
        Some("requester"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_self, StatusCode::FORBIDDEN);

    let (st_early, body_early) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{inst1_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE", "note": "Disetujui langsung" })),
    )
    .await?;
    assert_eq!(st_early, StatusCode::OK);
    let data_early = &body_early["data"];
    assert_eq!(data_early["success"], true);
    assert_eq!(data_early["action"], "APPROVE_FINAL");
    assert!(data_early.get("nextStepSequence").is_none());
    assert_eq!(data_early["retryable"], false);
    assert_eq!(
        data_early["consequence"],
        json!({ "type": "FINAL_APPROVAL", "status": "COMPLETED" })
    );
    assert_eq!(data_early["log"]["actionId"], APPROVE_ACTION_ID);
    assert_eq!(data_early["log"]["approverId"], h.approver1_id.to_string());
    let early_log_id = parse_uuid_field(&data_early["log"], "id")?;

    let loan1_status: Uuid =
        sqlx::query_scalar("SELECT status_id FROM inventory_loans WHERE id = $1")
            .bind(loan1_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(loan1_status.to_string(), LOAN_APPROVED_STATUS_ID);

    let (u1_status, u1_version): (Uuid, i32) =
        sqlx::query_as("SELECT status_id, version FROM inventory_asset_units WHERE id = $1")
            .bind(units_1[0])
            .fetch_one(&pool)
            .await?;
    assert_eq!(u1_status.to_string(), LOANED_STATUS_ID);
    assert_eq!(u1_version, 3);

    let (hist_code, hist_op_key, hist_note): (String, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT tt.code, h.operation_key, h.note
             FROM inventory_histories h
             JOIN inventory_transaction_types tt ON tt.id = h.transaction_type_id
             WHERE h.unit_id = $1",
        )
        .bind(units_1[0])
        .fetch_one(&pool)
        .await?;
    assert_eq!(hist_code, "TX-LOAN-OUT");
    assert_eq!(
        hist_op_key.as_deref(),
        Some(format!("{early_log_id}:{}", units_1[0]).as_str())
    );
    assert_eq!(
        hist_note.as_deref(),
        Some(format!("Peminjaman disetujui penuh (No. Peminjaman: {loan1_number})").as_str())
    );

    let (loan2_id, inst2_id, _) =
        create_pending_loan(&h.app, &units_2, "Uji teruskan tahap dua").await?;

    let (st_step1, body_step1) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{inst2_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE", "forwardToNextApprover": true })),
    )
    .await?;
    assert_eq!(st_step1, StatusCode::OK);
    assert_eq!(body_step1["data"]["action"], "APPROVE_STEP");
    assert_eq!(body_step1["data"]["nextStepSequence"], 2);
    assert_eq!(
        body_step1["data"]["consequence"],
        json!({ "type": "NONE", "status": "NOT_REQUIRED" })
    );
    assert_eq!(body_step1["data"]["retryable"], false);

    let (st_same, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{inst2_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_same, StatusCode::FORBIDDEN);

    let (st_no_next, body_no_next) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{inst2_id}/action"),
        Some("approver2"),
        Some(json!({ "action": "APPROVE", "forwardToNextApprover": true })),
    )
    .await?;
    assert_eq!(st_no_next, StatusCode::BAD_REQUEST);
    assert_eq!(body_no_next["code"], "NO_NEXT_APPROVER");

    let (st_step2, body_step2) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{inst2_id}/action"),
        Some("approver2"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_step2, StatusCode::OK);
    assert_eq!(body_step2["data"]["action"], "APPROVE_FINAL");
    assert_eq!(
        body_step2["data"]["log"]["approverId"],
        h.approver2_id.to_string()
    );

    let loan2_status: Uuid =
        sqlx::query_scalar("SELECT status_id FROM inventory_loans WHERE id = $1")
            .bind(loan2_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(loan2_status.to_string(), LOAN_APPROVED_STATUS_ID);

    let entries = h.audit.entries.lock().await;
    assert!(entries.iter().any(|e| {
        e.action == "inventory_approval.approve"
            && e.resource == "inventory_approval"
            && e.resource_id.as_deref() == Some(&inst2_id.to_string())
            && e.user_id.as_deref() == Some(&h.approver2_id.to_string())
    }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn mandatory_two_step_always_forwards_and_rejection_restores_units_with_cancel_history(
    pool: PgPool,
) -> TestResult {
    let unit_ids = seed_asset_with_units(&pool, "AST-MAND-001", 2).await?;
    let h = make_harness(pool.clone());

    let (st_wf, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Wajib 2 Tahap",
            "targetEntity": "InventoryLoan",
            "steps": [
                { "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true },
                { "stepSequence": 2, "approverRoleCode": "APPROVER_L2", "isMandatory": true }
            ]
        })),
    )
    .await?;
    assert_eq!(st_wf, StatusCode::CREATED);

    let (loan_id, instance_id, _) =
        create_pending_loan(&h.app, &unit_ids, "Peminjaman wajib dua tahap").await?;

    let (st_s1, body_s1) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE", "forwardToNextApprover": false })),
    )
    .await?;
    assert_eq!(st_s1, StatusCode::OK);
    assert_eq!(body_s1["data"]["action"], "APPROVE_STEP");
    assert_eq!(body_s1["data"]["nextStepSequence"], 2);

    let (st_rej, body_rej) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver2"),
        Some(json!({ "action": "REJECT", "note": "Jadwal bentrok" })),
    )
    .await?;
    assert_eq!(st_rej, StatusCode::OK);
    assert_eq!(body_rej["data"]["action"], "REJECT");
    assert_eq!(
        body_rej["data"]["consequence"],
        json!({ "type": "REJECTION", "status": "COMPLETED" })
    );
    assert_eq!(body_rej["data"]["log"]["actionId"], REJECT_ACTION_ID);
    assert_eq!(body_rej["data"]["retryable"], false);
    let rej_log_id = parse_uuid_field(&body_rej["data"]["log"], "id")?;

    let inst_status: Uuid =
        sqlx::query_scalar("SELECT status_id FROM approval_instances WHERE id = $1")
            .bind(instance_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(inst_status.to_string(), LOAN_REJECTED_STATUS_ID);

    let loan_status: Uuid =
        sqlx::query_scalar("SELECT status_id FROM inventory_loans WHERE id = $1")
            .bind(loan_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(loan_status.to_string(), LOAN_REJECTED_STATUS_ID);

    for uid in &unit_ids {
        let (st_id, ver): (Uuid, i32) =
            sqlx::query_as("SELECT status_id, version FROM inventory_asset_units WHERE id = $1")
                .bind(uid)
                .fetch_one(&pool)
                .await?;
        assert_eq!(st_id.to_string(), AVAILABLE_STATUS_ID);
        assert_eq!(ver, 3);

        let (code, op_key, prev_st, new_st, note): (
            String,
            Option<String>,
            Option<Uuid>,
            Option<Uuid>,
            Option<String>,
        ) = sqlx::query_as(
            "SELECT tt.code, h.operation_key, h.previous_status_id, h.new_status_id, h.note
             FROM inventory_histories h
             JOIN inventory_transaction_types tt ON tt.id = h.transaction_type_id
             WHERE h.unit_id = $1",
        )
        .bind(uid)
        .fetch_one(&pool)
        .await?;
        assert_eq!(code, "TX-LOAN-CANCEL");
        assert_eq!(
            op_key.as_deref(),
            Some(format!("{rej_log_id}:{uid}").as_str())
        );
        assert_eq!(
            prev_st.map(|u| u.to_string()).as_deref(),
            Some(LOAN_PENDING_STATUS_ID)
        );
        assert_eq!(
            new_st.map(|u| u.to_string()).as_deref(),
            Some(AVAILABLE_STATUS_ID)
        );
        assert_eq!(note.as_deref(), Some("Peminjaman ditolak (Jadwal bentrok)"));
    }

    let (st_again, body_again) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver2"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_again, StatusCode::BAD_REQUEST);
    assert_eq!(body_again["code"], "APPROVAL_NOT_PENDING");

    let entries = h.audit.entries.lock().await;
    assert!(entries.iter().any(|e| {
        e.action == "inventory_approval.reject"
            && e.resource == "inventory_approval"
            && e.resource_id.as_deref() == Some(&instance_id.to_string())
            && e.user_id.as_deref() == Some(&h.approver2_id.to_string())
    }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn process_approval_concurrent_race_allows_only_one_winner(pool: PgPool) -> TestResult {
    let unit_ids = seed_asset_with_units(&pool, "AST-RACE-APPR", 1).await?;
    let h = make_harness(pool.clone());

    let (st_wf, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Satu Tahap",
            "targetEntity": "InventoryLoan",
            "steps": [{ "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true }]
        })),
    )
    .await?;
    assert_eq!(st_wf, StatusCode::CREATED);

    let (_, instance_id, _) = create_pending_loan(&h.app, &unit_ids, "Balapan persetujuan").await?;
    let uri = format!("/inventory/approvals/{instance_id}/action");
    let (res_a, res_b) = tokio::join!(
        send_json(
            &h.app,
            Method::POST,
            &uri,
            Some("approver1"),
            Some(json!({ "action": "APPROVE" }))
        ),
        send_json(
            &h.app,
            Method::POST,
            &uri,
            Some("approver2"),
            Some(json!({ "action": "APPROVE" }))
        )
    );
    let results = [res_a?, res_b?];
    let winners = results
        .iter()
        .filter(|(st, _)| *st == StatusCode::OK)
        .count();
    let losers = results
        .iter()
        .filter(|(st, body)| {
            *st == StatusCode::BAD_REQUEST && body["code"] == "APPROVAL_NOT_PENDING"
        })
        .count();
    assert_eq!(winners, 1);
    assert_eq!(losers, 1);

    let log_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM approval_logs WHERE instance_id = $1")
            .bind(instance_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(log_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn process_approval_succeeds_on_single_connection_pool_without_deadlock(
    pool: PgPool,
) -> TestResult {
    let unit_ids = seed_asset_with_units(&pool, "AST-1CONN-APPR", 1).await?;
    let single_pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with((*pool.connect_options()).clone())
        .await?;
    let h = make_harness(single_pool.clone());

    let (st_wf, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("approver1"),
        Some(json!({
            "name": "Alur Satu Koneksi",
            "targetEntity": "InventoryLoan",
            "steps": [{ "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true }]
        })),
    )
    .await?;
    assert_eq!(st_wf, StatusCode::CREATED);

    let (_, instance_id, _) = create_pending_loan(&h.app, &unit_ids, "Uji satu koneksi").await?;

    let (st_pend, body_pend) = send_json(
        &h.app,
        Method::GET,
        "/inventory/approvals",
        Some("approver1"),
        None,
    )
    .await?;
    assert_eq!(st_pend, StatusCode::OK);
    assert_eq!(
        body_pend["data"].as_array().ok_or("missing pending")?.len(),
        1
    );

    let (st_act, body_act) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{instance_id}/action"),
        Some("approver1"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(st_act, StatusCode::OK);
    assert_eq!(body_act["data"]["action"], "APPROVE_FINAL");

    let _ = h.requester_id;
    single_pool.close().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn approvals_auth_permissions_body_limit_and_openapi(pool: PgPool) -> TestResult {
    let h = make_harness(pool);

    let (unauth, _) = send_json(&h.app, Method::GET, "/inventory/workflows", None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (forbid_usage, _) = send_json(
        &h.app,
        Method::GET,
        "/inventory/workflows/role-usage",
        Some("read-only"),
        None,
    )
    .await?;
    assert_eq!(forbid_usage, StatusCode::FORBIDDEN);

    let (forbid_create, _) = send_json(
        &h.app,
        Method::POST,
        "/inventory/workflows",
        Some("read-only"),
        Some(json!({
            "name": "Ditolak",
            "targetEntity": "InventoryLoan",
            "steps": [{ "stepSequence": 1, "approverRoleCode": "APPROVER_L1", "isMandatory": true }]
        })),
    )
    .await?;
    assert_eq!(forbid_create, StatusCode::FORBIDDEN);

    let (forbid_act, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/inventory/approvals/{}/action", Uuid::new_v4()),
        Some("read-only"),
        Some(json!({ "action": "APPROVE" })),
    )
    .await?;
    assert_eq!(forbid_act, StatusCode::FORBIDDEN);

    let (not_found, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/inventory/workflows/{}", Uuid::new_v4()),
        Some("read-only"),
        None,
    )
    .await?;
    assert_eq!(not_found, StatusCode::NOT_FOUND);

    let oversized = vec![b'a'; DEFAULT_BODY_LIMIT_BYTES + 1];
    let limit_resp = h
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/inventory/workflows")
                .header("authorization", "Bearer approver1")
                .header("content-type", "application/json")
                .header("content-length", oversized.len())
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(limit_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let doc = build_openapi_document();
    let json = serde_json::to_value(doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;

    let role_usage = paths
        .get("/inventory/workflows/role-usage")
        .ok_or("missing /inventory/workflows/role-usage")?;
    assert!(role_usage.get("get").is_some());

    let wf_col = paths
        .get("/inventory/workflows")
        .ok_or("missing /inventory/workflows")?;
    assert!(wf_col.get("get").is_some());
    assert!(wf_col.get("post").is_some());

    let wf_item = paths
        .get("/inventory/workflows/{id}")
        .ok_or("missing /inventory/workflows/{id}")?;
    assert!(wf_item.get("get").is_some());

    let appr_col = paths
        .get("/inventory/approvals")
        .ok_or("missing /inventory/approvals")?;
    assert!(appr_col.get("get").is_some());

    let appr_act = paths
        .get("/inventory/approvals/{id}/action")
        .ok_or("missing /inventory/approvals/{id}/action")?;
    assert!(appr_act.get("post").is_some());

    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    for schema in [
        "ApprovalDecision",
        "ApprovalProcessAction",
        "ApprovalConsequenceType",
        "ApprovalConsequenceStatus",
        "RoleUsageDto",
        "ApprovalStepDto",
        "ApprovalWorkflowDto",
        "ApprovalLogDto",
        "ApprovalConsequenceDto",
        "ApprovalProcessResultDto",
        "PendingApprovalLoanItemAssetDto",
        "PendingApprovalLoanItemUnitDto",
        "PendingApprovalLoanItemDto",
        "PendingApprovalLoanDetailsDto",
        "PendingApprovalDto",
        "CreateWorkflowStepInput",
        "CreateWorkflowInput",
        "ApproveActionInput",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
