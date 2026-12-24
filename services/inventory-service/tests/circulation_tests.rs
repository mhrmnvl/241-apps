use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use inventory_service::app::build_router;
use inventory_service::openapi::build_openapi_document;
use inventory_service::state::InventoryState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::middleware::DEFAULT_BODY_LIMIT_BYTES;
use platform_core::time::{jakarta_tz, today_jakarta};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ALL_LOAN_PERMS: &[&str] = &[
    "inventory-loans.read",
    "inventory-loans.create",
    "inventory-loans.update",
];

const AVAILABLE_STATUS_ID: &str = "10000000-0000-0000-0000-000000000001";
const LOAN_PENDING_STATUS_ID: &str = "10000000-0000-0000-0000-000000000002";
const LOAN_APPROVED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000003";
const LOANED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000004";
const LOAN_RETURNED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000005";

struct FakeIdentity {
    user_id: Uuid,
    permissions: Vec<String>,
}

#[async_trait]
impl IdentityPort for FakeIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        if access_token != "valid-token" {
            return Ok(None);
        }
        Ok(Some(Identity {
            user_id: self.user_id.to_string(),
            username: "circulation-tester@mts241".to_owned(),
            session_id: "sess-circ".to_owned(),
            roles: vec![],
            permissions: self.permissions.clone(),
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

fn make_app(pool: PgPool, permissions: &[&str]) -> (Router, Arc<FakeAuditLog>, Uuid) {
    let user_id = Uuid::new_v4();
    let audit = Arc::new(FakeAuditLog::default());
    let state = InventoryState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity {
            user_id,
            permissions: permissions.iter().map(|s| (*s).to_owned()).collect(),
        }),
        audit_log: audit.clone(),
    };
    (build_router(state), audit, user_id)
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
        .ok_or_else(|| format!("missing string {field}"))?;
    Ok(Uuid::parse_str(raw)?)
}

struct SeedFixture {
    condition_good: Uuid,
    condition_minor: Uuid,
    asset_id: Uuid,
    unit_ids: Vec<Uuid>,
}

struct BaseRefs {
    category_id: Uuid,
    condition_good: Uuid,
    condition_minor: Uuid,
    location_id: Uuid,
}

async fn load_base_refs(pool: &PgPool) -> Result<BaseRefs, Box<dyn std::error::Error>> {
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_categories WHERE code = 'ELECTRONICS'")
            .fetch_one(pool)
            .await?;
    let condition_good: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'GOOD'")
            .fetch_one(pool)
            .await?;
    let condition_minor: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'MINOR_DAMAGE'")
            .fetch_one(pool)
            .await?;
    let location_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_locations (code, name)
         VALUES ($1, 'Gudang Utama')
         ON CONFLICT (code) DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind("GUDANG-CIRC")
    .fetch_one(pool)
    .await?;
    Ok(BaseRefs {
        category_id,
        condition_good,
        condition_minor,
        location_id,
    })
}

async fn seed_asset_with_units(
    pool: &PgPool,
    asset_number: &str,
    unit_count: usize,
) -> Result<SeedFixture, Box<dyn std::error::Error>> {
    let refs = load_base_refs(pool).await?;
    let avail_status = Uuid::parse_str(AVAILABLE_STATUS_ID)?;
    let count_i32 = i32::try_from(unit_count)?;
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_assets (
             asset_number, name, category_id, purchase_date, purchase_price, next_unit_seq
         ) VALUES ($1, 'Proyektor Sirkulasi', $2, '2026-01-15', 5000000, $3)
         RETURNING id",
    )
    .bind(asset_number)
    .bind(refs.category_id)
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
             ) VALUES ($1, $2, $2, 5000000, $3, $4, $5)
             RETURNING id",
        )
        .bind(asset_id)
        .bind(&unit_no)
        .bind(refs.condition_good)
        .bind(avail_status)
        .bind(refs.location_id)
        .fetch_one(pool)
        .await?;
        unit_ids.push(unit_id);
    }

    Ok(SeedFixture {
        condition_good: refs.condition_good,
        condition_minor: refs.condition_minor,
        asset_id,
        unit_ids,
    })
}

async fn insert_active_loan_workflow(pool: &PgPool) -> Result<Uuid, Box<dyn std::error::Error>> {
    let wf_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval_workflows (name, target_entity, is_active)
         VALUES ('Alur Pinjaman Standar', 'InventoryLoan', true)
         RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO approval_steps (workflow_id, step_sequence, approver_role_code, is_mandatory)
         VALUES ($1, 1, 'INVENTORY_ADMIN', true)",
    )
    .bind(wf_id)
    .execute(pool)
    .await?;
    Ok(wf_id)
}

#[sqlx::test(migrations = "./migrations")]
async fn create_loan_auto_approves_without_active_workflow_and_records_loan_out_history(
    pool: PgPool,
) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-AUTO-001", 2).await?;
    let (app, audit, user_id) = make_app(pool.clone(), ALL_LOAN_PERMS);

    let (st, body) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-20",
            "purpose": "Presentasi rapat wali murid",
            "unitIds": fx.unit_ids
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let loan_id = parse_uuid_field(&body["data"], "id")?;
    let loan_number = body["data"]["loanNumber"]
        .as_str()
        .ok_or("missing loanNumber")?
        .to_owned();
    let today_str = today_jakarta(&jakarta_tz()).strftime("%Y%m%d").to_string();
    assert_eq!(loan_number, format!("LN-{today_str}-0001"));
    assert_eq!(body["data"]["requesterId"], user_id.to_string());
    assert_eq!(body["data"]["statusId"], LOAN_APPROVED_STATUS_ID);
    assert_eq!(body["data"]["status"]["systemKey"], "LOAN_APPROVED");
    assert_eq!(body["data"]["workflowInstanceId"], Value::Null);
    assert_eq!(body["data"]["actualReturnDate"], Value::Null);

    let items = body["data"]["items"].as_array().ok_or("missing items")?;
    assert_eq!(items.len(), 2);
    for item in items {
        assert_eq!(item["unit"]["status"]["systemKey"], "LOANED");
        assert_eq!(item["unit"]["statusId"], LOANED_STATUS_ID);
        assert_eq!(item["unit"]["version"], 2);
        assert_eq!(item["unit"]["asset"]["assetNumber"], "AST-AUTO-001");
        assert_eq!(item["unit"]["location"]["code"], "GUDANG-CIRC");
        assert_eq!(item["unit"]["condition"]["code"], "GOOD");
    }

    let (st_get, body_get) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/loans/{loan_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(body_get["data"]["loanNumber"], loan_number);

    let (st_list, body_list) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/loans?keyword=wali&statusId=all&requesterId={user_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body_list["meta"]["total"], 1);
    assert_eq!(body_list["data"][0]["id"], loan_id.to_string());

    let (st_hist, body_hist) = send_json(
        &app,
        Method::GET,
        "/inventory/histories",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_hist, StatusCode::OK);
    let hist_items = body_hist["data"].as_array().ok_or("missing histories")?;
    assert_eq!(hist_items.len(), 2);
    let expected_note = format!("Peminjaman otomatis disetujui (No. {loan_number})");
    for h in hist_items {
        assert_eq!(h["transactionType"]["code"], "TX-LOAN-OUT");
        assert_eq!(h["transactionType"]["direction"], "OUT");
        assert_eq!(h["previousStatusId"], AVAILABLE_STATUS_ID);
        assert_eq!(h["newStatusId"], LOANED_STATUS_ID);
        assert_eq!(h["note"], expected_note);
        assert_eq!(h["changedById"], user_id.to_string());
        assert_eq!(h["unit"]["status"]["systemKey"], "LOANED");
    }

    let entries = audit.entries.lock().await;
    assert!(entries.iter().any(|e| {
        e.action == "inventory-loans.create"
            && e.resource == "inventory-loans"
            && e.resource_id.as_deref() == Some(&loan_id.to_string())
            && e.user_id.as_deref() == Some(&user_id.to_string())
    }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_loan_creates_pending_approval_instance_when_active_workflow_exists(
    pool: PgPool,
) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-WF-001", 1).await?;
    let wf_id = insert_active_loan_workflow(&pool).await?;
    let (app, _, _) = make_app(pool.clone(), ALL_LOAN_PERMS);

    let (st, body) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-22",
            "purpose": "Kegiatan ekstrakurikuler",
            "unitIds": fx.unit_ids
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let loan_id = parse_uuid_field(&body["data"], "id")?;
    let instance_id = parse_uuid_field(&body["data"], "workflowInstanceId")?;
    assert_eq!(body["data"]["statusId"], LOAN_PENDING_STATUS_ID);
    assert_eq!(body["data"]["status"]["systemKey"], "LOAN_PENDING");
    assert_eq!(
        body["data"]["items"][0]["unit"]["status"]["systemKey"],
        "LOAN_PENDING"
    );
    assert_eq!(body["data"]["items"][0]["unit"]["version"], 2);

    let row: (Uuid, Uuid, i32, Uuid) = sqlx::query_as(
        "SELECT workflow_id, reference_id, current_step_sequence, status_id
         FROM approval_instances
         WHERE id = $1",
    )
    .bind(instance_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(row.0, wf_id);
    assert_eq!(row.1, loan_id);
    assert_eq!(row.2, 1);
    assert_eq!(row.3, Uuid::parse_str(LOAN_PENDING_STATUS_ID)?);

    let history_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM inventory_histories")
        .fetch_one(&pool)
        .await?;
    assert_eq!(history_count, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_loan_concurrent_double_borrow_allows_only_one_winner(pool: PgPool) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-RACE-001", 1).await?;
    let (app, _, _) = make_app(pool.clone(), ALL_LOAN_PERMS);

    let payload = json!({
        "expectedReturnDate": "2026-12-25",
        "purpose": "Pinjaman paralel",
        "unitIds": fx.unit_ids
    });
    let (res_a, res_b) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/inventory/loans",
            Some("valid-token"),
            Some(payload.clone())
        ),
        send_json(
            &app,
            Method::POST,
            "/inventory/loans",
            Some("valid-token"),
            Some(payload)
        )
    );
    let (st_a, body_a) = res_a?;
    let (st_b, body_b) = res_b?;
    let results = [(st_a, body_a), (st_b, body_b)];
    let winners = results
        .iter()
        .filter(|(st, _)| *st == StatusCode::CREATED)
        .count();
    let losers = results
        .iter()
        .filter(|(st, body)| *st == StatusCode::BAD_REQUEST && body["code"] == "UNIT_NOT_LENDABLE")
        .count();
    assert_eq!(winners, 1);
    assert_eq!(losers, 1);

    let loan_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM inventory_loans")
        .fetch_one(&pool)
        .await?;
    assert_eq!(loan_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_loan_concurrent_numbering_produces_distinct_sequential_numbers(
    pool: PgPool,
) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-NUM-001", 2).await?;
    let (app, _, _) = make_app(pool, ALL_LOAN_PERMS);

    let payload_a = json!({
        "expectedReturnDate": "2026-12-25",
        "purpose": "Pinjam unit satu",
        "unitIds": [fx.unit_ids[0]]
    });
    let payload_b = json!({
        "expectedReturnDate": "2026-12-25",
        "purpose": "Pinjam unit dua",
        "unitIds": [fx.unit_ids[1]]
    });
    let (res_a, res_b) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/inventory/loans",
            Some("valid-token"),
            Some(payload_a)
        ),
        send_json(
            &app,
            Method::POST,
            "/inventory/loans",
            Some("valid-token"),
            Some(payload_b)
        )
    );
    let (st_a, body_a) = res_a?;
    let (st_b, body_b) = res_b?;
    assert_eq!(st_a, StatusCode::CREATED);
    assert_eq!(st_b, StatusCode::CREATED);

    let mut numbers = vec![
        body_a["data"]["loanNumber"]
            .as_str()
            .ok_or("missing loanNumber A")?
            .to_owned(),
        body_b["data"]["loanNumber"]
            .as_str()
            .ok_or("missing loanNumber B")?
            .to_owned(),
    ];
    numbers.sort();
    let today_str = today_jakarta(&jakarta_tz()).strftime("%Y%m%d").to_string();
    assert_eq!(
        numbers,
        vec![
            format!("LN-{today_str}-0001"),
            format!("LN-{today_str}-0002")
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_loan_rejects_unit_whose_parent_asset_is_soft_deleted(pool: PgPool) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-ORPHAN-001", 1).await?;
    sqlx::query("UPDATE inventory_assets SET deleted_at = now() WHERE id = $1")
        .bind(fx.asset_id)
        .execute(&pool)
        .await?;

    let (app, _, _) = make_app(pool, ALL_LOAN_PERMS);
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-28",
            "purpose": "Coba pinjam unit yatim",
            "unitIds": fx.unit_ids
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "PARENT_ASSET_DELETED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn return_loan_persists_returned_condition_updates_unit_and_rejects_invalid_states(
    pool: PgPool,
) -> TestResult {
    let fx_pending = seed_asset_with_units(&pool, "AST-RET-PEND", 1).await?;
    let wf_id = insert_active_loan_workflow(&pool).await?;
    let (app, audit, user_id) = make_app(pool.clone(), ALL_LOAN_PERMS);

    let (st_pend, body_pend) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-20",
            "purpose": "Pinjaman pending",
            "unitIds": fx_pending.unit_ids
        })),
    )
    .await?;
    assert_eq!(st_pend, StatusCode::CREATED);
    let pending_loan_id = parse_uuid_field(&body_pend["data"], "id")?;

    let (st_ret_pend, body_ret_pend) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{pending_loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [{
                "unitId": fx_pending.unit_ids[0],
                "returnedConditionId": fx_pending.condition_good
            }]
        })),
    )
    .await?;
    assert_eq!(st_ret_pend, StatusCode::BAD_REQUEST);
    assert_eq!(body_ret_pend["code"], "LOAN_NOT_RETURNABLE");

    sqlx::query("UPDATE approval_workflows SET is_active = false WHERE id = $1")
        .bind(wf_id)
        .execute(&pool)
        .await?;

    let fx = seed_asset_with_units(&pool, "AST-RET-OK", 2).await?;
    let (st_loan, body_loan) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-20",
            "purpose": "Pinjaman dua unit",
            "unitIds": fx.unit_ids
        })),
    )
    .await?;
    assert_eq!(st_loan, StatusCode::CREATED);
    let loan_id = parse_uuid_field(&body_loan["data"], "id")?;
    let loan_number = body_loan["data"]["loanNumber"]
        .as_str()
        .ok_or("missing loanNumber")?
        .to_owned();

    let (st_partial, body_partial) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [{
                "unitId": fx.unit_ids[0],
                "returnedConditionId": fx.condition_good
            }]
        })),
    )
    .await?;
    assert_eq!(st_partial, StatusCode::BAD_REQUEST);
    assert_eq!(body_partial["code"], "RETURN_UNITS_INCOMPLETE");

    let (st_bad_cond, body_bad_cond) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [
                {
                    "unitId": fx.unit_ids[0],
                    "returnedConditionId": Uuid::new_v4()
                },
                {
                    "unitId": fx.unit_ids[1],
                    "returnedConditionId": fx.condition_good
                }
            ]
        })),
    )
    .await?;
    assert_eq!(st_bad_cond, StatusCode::BAD_REQUEST);
    assert_eq!(body_bad_cond["code"], "RETURN_CONDITION_NOT_FOUND");

    let (st_ret, body_ret) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [
                {
                    "unitId": fx.unit_ids[0],
                    "returnedConditionId": fx.condition_minor,
                    "notes": "Lensa sedikit tergores"
                },
                {
                    "unitId": fx.unit_ids[1],
                    "returnedConditionId": fx.condition_good
                }
            ]
        })),
    )
    .await?;
    assert_eq!(st_ret, StatusCode::OK);
    assert_eq!(body_ret["data"]["statusId"], LOAN_RETURNED_STATUS_ID);
    assert_eq!(body_ret["data"]["status"]["systemKey"], "LOAN_RETURNED");
    assert_eq!(
        body_ret["data"]["actualReturnDate"],
        today_jakarta(&jakarta_tz()).to_string()
    );

    let items = body_ret["data"]["items"]
        .as_array()
        .ok_or("missing items")?;
    let item0 = items
        .iter()
        .find(|i| i["unitId"] == fx.unit_ids[0].to_string())
        .ok_or("missing item 0")?;
    assert_eq!(item0["returnedConditionId"], fx.condition_minor.to_string());
    assert_eq!(item0["notes"], "Lensa sedikit tergores");
    assert_eq!(item0["unit"]["status"]["systemKey"], "AVAILABLE");
    assert_eq!(item0["unit"]["conditionId"], fx.condition_minor.to_string());
    assert_eq!(item0["unit"]["version"], 3);

    let item1 = items
        .iter()
        .find(|i| i["unitId"] == fx.unit_ids[1].to_string())
        .ok_or("missing item 1")?;
    assert_eq!(item1["returnedConditionId"], fx.condition_good.to_string());
    assert_eq!(item1["notes"], Value::Null);
    assert_eq!(item1["unit"]["status"]["systemKey"], "AVAILABLE");
    assert_eq!(item1["unit"]["conditionId"], fx.condition_good.to_string());
    assert_eq!(item1["unit"]["version"], 3);

    let (st_hist, body_hist) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/histories?unitId={}", fx.unit_ids[0]),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_hist, StatusCode::OK);
    let hist_u0 = body_hist["data"].as_array().ok_or("missing hist")?;
    let ret_h0 = hist_u0
        .iter()
        .find(|h| h["transactionType"]["code"] == "TX-LOAN-IN")
        .ok_or("missing TX-LOAN-IN for u0")?;
    assert_eq!(ret_h0["previousConditionId"], fx.condition_good.to_string());
    assert_eq!(ret_h0["newConditionId"], fx.condition_minor.to_string());
    assert_eq!(ret_h0["previousStatusId"], LOANED_STATUS_ID);
    assert_eq!(ret_h0["newStatusId"], AVAILABLE_STATUS_ID);
    assert_eq!(ret_h0["note"], "Lensa sedikit tergores");
    assert_eq!(ret_h0["changedById"], user_id.to_string());

    let (st_hist1, body_hist1) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/histories?unitId={}", fx.unit_ids[1]),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_hist1, StatusCode::OK);
    let hist_u1 = body_hist1["data"].as_array().ok_or("missing hist1")?;
    let ret_h1 = hist_u1
        .iter()
        .find(|h| h["transactionType"]["code"] == "TX-LOAN-IN")
        .ok_or("missing TX-LOAN-IN for u1")?;
    assert_eq!(
        ret_h1["note"],
        format!("Pengembalian pinjaman (No. {loan_number})")
    );

    let (st_dup, body_dup) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [
                {
                    "unitId": fx.unit_ids[0],
                    "returnedConditionId": fx.condition_good
                },
                {
                    "unitId": fx.unit_ids[1],
                    "returnedConditionId": fx.condition_good
                }
            ]
        })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::BAD_REQUEST);
    assert_eq!(body_dup["code"], "LOAN_ALREADY_RETURNED");

    let entries = audit.entries.lock().await;
    assert!(entries.iter().any(|e| {
        e.action == "inventory-loans.return"
            && e.resource == "inventory-loans"
            && e.resource_id.as_deref() == Some(&loan_id.to_string())
    }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_and_return_loan_succeed_on_single_connection_pool_without_deadlock(
    pool: PgPool,
) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-SINGLE-001", 1).await?;
    let single_pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with((*pool.connect_options()).clone())
        .await?;
    let (app, _, _) = make_app(single_pool.clone(), ALL_LOAN_PERMS);

    let (st_create, body_create) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-30",
            "purpose": "Uji kolam satu koneksi",
            "unitIds": fx.unit_ids
        })),
    )
    .await?;
    assert_eq!(st_create, StatusCode::CREATED);
    let loan_id = parse_uuid_field(&body_create["data"], "id")?;

    let (st_ret, body_ret) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [{
                "unitId": fx.unit_ids[0],
                "returnedConditionId": fx.condition_good
            }]
        })),
    )
    .await?;
    assert_eq!(st_ret, StatusCode::OK);
    assert_eq!(body_ret["data"]["status"]["systemKey"], "LOAN_RETURNED");

    single_pool.close().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_histories_excludes_soft_deleted_units_and_paginates_with_id_tie_breaker(
    pool: PgPool,
) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-HIST-001", 2).await?;
    let (app, _, _) = make_app(pool.clone(), ALL_LOAN_PERMS);

    for cycle in 1..=2 {
        let (st_c, b_c) = send_json(
            &app,
            Method::POST,
            "/inventory/loans",
            Some("valid-token"),
            Some(json!({
                "expectedReturnDate": "2026-12-20",
                "purpose": format!("Siklus {cycle}"),
                "unitIds": [fx.unit_ids[0]]
            })),
        )
        .await?;
        assert_eq!(st_c, StatusCode::CREATED);
        let lid = parse_uuid_field(&b_c["data"], "id")?;
        let (st_r, _) = send_json(
            &app,
            Method::POST,
            &format!("/inventory/loans/{lid}/return"),
            Some("valid-token"),
            Some(json!({
                "items": [{
                    "unitId": fx.unit_ids[0],
                    "returnedConditionId": fx.condition_good
                }]
            })),
        )
        .await?;
        assert_eq!(st_r, StatusCode::OK);
    }

    let (st_u2, b_u2) = send_json(
        &app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-20",
            "purpose": "Unit akan dihapus",
            "unitIds": [fx.unit_ids[1]]
        })),
    )
    .await?;
    assert_eq!(st_u2, StatusCode::CREATED);
    let u2_loan_id = parse_uuid_field(&b_u2["data"], "id")?;
    let (st_u2_ret, _) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/loans/{u2_loan_id}/return"),
        Some("valid-token"),
        Some(json!({
            "items": [{
                "unitId": fx.unit_ids[1],
                "returnedConditionId": fx.condition_good
            }]
        })),
    )
    .await?;
    assert_eq!(st_u2_ret, StatusCode::OK);

    sqlx::query("UPDATE inventory_asset_units SET deleted_at = now() WHERE id = $1")
        .bind(fx.unit_ids[1])
        .execute(&pool)
        .await?;

    let (st_deleted_loan, b_deleted_loan) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/loans/{u2_loan_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_deleted_loan, StatusCode::OK);
    assert_eq!(b_deleted_loan["data"]["items"][0]["unit"], Value::Null);

    sqlx::query("UPDATE inventory_histories SET changed_at = '2026-06-01T00:00:00Z'")
        .execute(&pool)
        .await?;

    let expected_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT h.id
         FROM inventory_histories h
         JOIN inventory_asset_units u ON u.id = h.unit_id
         JOIN inventory_assets a ON a.id = u.asset_id
         WHERE u.deleted_at IS NULL AND a.deleted_at IS NULL
         ORDER BY h.changed_at DESC, h.id ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(expected_ids.len(), 4);

    let (st_p1, body_p1) = send_json(
        &app,
        Method::GET,
        "/inventory/histories?page=1&limit=2",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_p1, StatusCode::OK);
    assert_eq!(body_p1["meta"]["total"], 4);

    let (st_p2, body_p2) = send_json(
        &app,
        Method::GET,
        "/inventory/histories?page=2&limit=2",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_p2, StatusCode::OK);

    let mut paged_ids = Vec::new();
    for page in [&body_p1, &body_p2] {
        for item in page["data"].as_array().ok_or("missing data")? {
            paged_ids.push(parse_uuid_field(item, "id")?);
        }
    }
    assert_eq!(paged_ids, expected_ids);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn circulation_auth_permissions_body_limit_and_openapi(pool: PgPool) -> TestResult {
    let fx = seed_asset_with_units(&pool, "AST-AUTH-001", 1).await?;
    let (app, _, _) = make_app(pool.clone(), ALL_LOAN_PERMS);

    let (unauth_st, _) = send_json(&app, Method::GET, "/inventory/loans", None, None).await?;
    assert_eq!(unauth_st, StatusCode::UNAUTHORIZED);

    let (ro_app, _, _) = make_app(pool, &["inventory-loans.read"]);
    let (forbid_st, _) = send_json(
        &ro_app,
        Method::POST,
        "/inventory/loans",
        Some("valid-token"),
        Some(json!({
            "expectedReturnDate": "2026-12-20",
            "purpose": "Ditolak tanpa izin",
            "unitIds": fx.unit_ids
        })),
    )
    .await?;
    assert_eq!(forbid_st, StatusCode::FORBIDDEN);

    let oversized = vec![b'a'; DEFAULT_BODY_LIMIT_BYTES + 1];
    let limit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/inventory/loans")
                .header("authorization", "Bearer valid-token")
                .header("content-type", "application/json")
                .header("content-length", oversized.len())
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(limit_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let doc = build_openapi_document();
    let json = serde_json::to_value(doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    let loans_col = paths
        .get("/inventory/loans")
        .ok_or("missing /inventory/loans")?;
    assert!(loans_col.get("get").is_some());
    assert!(loans_col.get("post").is_some());

    let loan_item = paths
        .get("/inventory/loans/{id}")
        .ok_or("missing /inventory/loans/{id}")?;
    assert!(loan_item.get("get").is_some());

    let loan_return = paths
        .get("/inventory/loans/{id}/return")
        .ok_or("missing /inventory/loans/{id}/return")?;
    assert!(loan_return.get("post").is_some());

    let histories = paths
        .get("/inventory/histories")
        .ok_or("missing /inventory/histories")?;
    assert!(histories.get("get").is_some());

    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    for schema in [
        "CirculationUnitAssetDto",
        "CirculationUnitDto",
        "InventoryLoanItemDto",
        "InventoryLoanDto",
        "InventoryTransactionTypeDto",
        "InventoryHistoryDto",
        "CreateLoanInput",
        "ReturnLoanItemInput",
        "ReturnLoanInput",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
