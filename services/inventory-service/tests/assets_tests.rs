use std::sync::Arc;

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
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ALL_ASSET_PERMS: &[&str] = &[
    "inventory-assets.read",
    "inventory-assets.create",
    "inventory-assets.update",
    "inventory-assets.delete",
];

const AVAILABLE_STATUS_ID: &str = "10000000-0000-0000-0000-000000000001";
const LOAN_PENDING_STATUS_ID: &str = "10000000-0000-0000-0000-000000000002";
const LOAN_APPROVED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000003";
const LOANED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000004";
const LOAN_RETURNED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000005";
const LOAN_REJECTED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000006";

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
            username: "asset-tester@mts241".to_owned(),
            session_id: "sess-asset".to_owned(),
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

struct SeedRefs {
    category_electronics: Uuid,
    condition_good: Uuid,
    condition_minor: Uuid,
    condition_major: Uuid,
    funding_bos: Uuid,
    location_a: Uuid,
    location_b: Uuid,
}

async fn seed_refs(pool: &PgPool) -> Result<SeedRefs, Box<dyn std::error::Error>> {
    let category_electronics: Uuid =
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
    let condition_major: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'MAJOR_DAMAGE'")
            .fetch_one(pool)
            .await?;
    let funding_bos: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_funding_sources WHERE code = 'BOS'")
            .fetch_one(pool)
            .await?;
    let location_a: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_locations (code, name) VALUES ('LAB-A', 'Lab A') RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let location_b: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_locations (code, name) VALUES ('LAB-B', 'Lab B') RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    Ok(SeedRefs {
        category_electronics,
        condition_good,
        condition_minor,
        condition_major,
        funding_bos,
        location_a,
        location_b,
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn create_asset_generates_numbers_handles_custom_barcode_and_50_char_category_code(
    pool: PgPool,
) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, audit, user_id) = make_app(pool.clone(), ALL_ASSET_PERMS);

    let (st_manual, body_manual) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Laptop Manual",
            "quantity": 1,
            "categoryId": refs.category_electronics,
            "assetNumber": "AST-ELECTRONICS/2026/001",
            "barcode": "BC-LAPTOP-001",
            "purchaseDate": "2026-03-15",
            "purchasePrice": 7_500_000,
            "usefulLifeMonths": 48,
            "fundingSourceId": refs.funding_bos,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good,
            "notes": "Unit pertama"
        })),
    )
    .await?;
    assert_eq!(st_manual, StatusCode::CREATED);
    assert_eq!(
        body_manual["data"]["assetNumber"],
        "AST-ELECTRONICS/2026/001"
    );
    assert_eq!(body_manual["data"]["version"], 1);
    assert_eq!(body_manual["data"]["_count"]["units"], 1);
    assert_eq!(body_manual["data"]["category"]["code"], "ELECTRONICS");
    assert_eq!(body_manual["data"]["fundingSource"]["code"], "BOS");
    let manual_units = body_manual["data"]["units"]
        .as_array()
        .ok_or("missing units")?;
    assert_eq!(manual_units.len(), 1);
    assert_eq!(manual_units[0]["unitNumber"], "AST-ELECTRONICS/2026/001-01");
    assert_eq!(manual_units[0]["barcode"], "BC-LAPTOP-001");
    assert_eq!(manual_units[0]["currentBookValue"], 7_500_000);
    assert!(manual_units[0].get("asset").is_none());

    let (st_auto, body_auto) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Proyektor Kelas",
            "quantity": 3,
            "categoryId": refs.category_electronics,
            "barcode": "SHOULD-BE-IGNORED-FOR-MULTI",
            "purchaseDate": "2026-05-01",
            "purchasePrice": 4_000_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_auto, StatusCode::CREATED);
    assert_eq!(body_auto["data"]["assetNumber"], "AST-ELECTRONICS/2026/002");
    assert_eq!(body_auto["data"]["_count"]["units"], 3);
    let multi_units = body_auto["data"]["units"]
        .as_array()
        .ok_or("missing units")?;
    assert_eq!(multi_units.len(), 3);
    for (idx, suffix) in ["01", "02", "03"].iter().enumerate() {
        let expected_unit_no = format!("AST-ELECTRONICS/2026/002-{suffix}");
        assert_eq!(multi_units[idx]["unitNumber"], expected_unit_no);
        assert_eq!(multi_units[idx]["barcode"], expected_unit_no);
        assert_eq!(multi_units[idx]["currentBookValue"], 4_000_000);
    }

    let long_cat_code = "c".repeat(50);
    let long_cat_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_categories (code, name) VALUES ($1, 'Kategori Panjang') RETURNING id",
    )
    .bind(&long_cat_code)
    .fetch_one(&pool)
    .await?;
    let (st_long, body_long) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Perangkat Kategori 50",
            "quantity": 1,
            "categoryId": long_cat_id,
            "purchaseDate": "2026-08-17",
            "purchasePrice": 1_000_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_long, StatusCode::CREATED);
    let generated_asset_no = body_long["data"]["assetNumber"]
        .as_str()
        .ok_or("missing assetNumber")?;
    assert_eq!(
        generated_asset_no,
        format!("AST-{}/2026/001", long_cat_code.to_uppercase())
    );
    assert!(generated_asset_no.len() <= 80);
    let generated_unit_no = body_long["data"]["units"][0]["unitNumber"]
        .as_str()
        .ok_or("missing unitNumber")?;
    assert_eq!(generated_unit_no, format!("{generated_asset_no}-01"));
    assert!(generated_unit_no.len() <= 100);

    let entries = audit.entries.lock().await;
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.action == "inventory-assets.create"
                && e.user_id.as_deref() == Some(&user_id.to_string()))
            .count(),
        3
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn add_units_concurrent_race_assigns_unique_monotonic_unit_numbers(
    pool: PgPool,
) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, audit, _) = make_app(pool, ALL_ASSET_PERMS);

    let (st, created) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Kursi Kelas",
            "quantity": 1,
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-01-10",
            "purchasePrice": 500_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let asset_id = parse_uuid_field(&created["data"], "id")?;
    let asset_no = created["data"]["assetNumber"]
        .as_str()
        .ok_or("missing assetNumber")?
        .to_owned();

    let payload = json!({
        "quantity": 3,
        "conditionId": refs.condition_good,
        "statusId": AVAILABLE_STATUS_ID,
        "locationId": refs.location_b
    });
    let uri = format!("/inventory/assets/{asset_id}/units");
    let (res_a, res_b) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            &uri,
            Some("valid-token"),
            Some(payload.clone())
        ),
        send_json(&app, Method::POST, &uri, Some("valid-token"), Some(payload))
    );
    let (st_a, body_a) = res_a?;
    let (st_b, body_b) = res_b?;
    assert_eq!(st_a, StatusCode::CREATED);
    assert_eq!(st_b, StatusCode::CREATED);
    for body in [&body_a, &body_b] {
        let units = body["data"].as_array().ok_or("missing units")?;
        assert!(units.len() >= 4);
        for unit in units {
            assert_eq!(unit["asset"]["id"], asset_id.to_string());
            assert_eq!(unit["asset"]["assetNumber"], asset_no);
            assert_eq!(unit["asset"]["category"]["code"], "ELECTRONICS");
        }
    }

    let (st_get, body_get) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/assets/{asset_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(body_get["data"]["version"], 3);
    assert_eq!(body_get["data"]["_count"]["units"], 7);
    let units = body_get["data"]["units"]
        .as_array()
        .ok_or("missing units")?;
    let actual_numbers: Vec<&str> = units
        .iter()
        .filter_map(|u| u["unitNumber"].as_str())
        .collect();
    let expected_numbers: Vec<String> = (1..=7).map(|n| format!("{asset_no}-{n:02}")).collect();
    assert_eq!(actual_numbers.len(), 7);
    for (actual, expected) in actual_numbers.iter().zip(expected_numbers.iter()) {
        assert_eq!(actual, expected);
    }

    let entries = audit.entries.lock().await;
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.action == "inventory-assets.create-unit")
            .count(),
        2
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_unit_blocks_status_change_on_loaned_unit_and_rejects_manual_loan_statuses(
    pool: PgPool,
) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, audit, _) = make_app(pool.clone(), ALL_ASSET_PERMS);

    let custom_status_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_statuses (code, name, allow_transactions, system_key) \
         VALUES ('MAINT', 'Perawatan', false, NULL) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    let (st_create, body_create) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Kamera Lab",
            "quantity": 1,
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-02-01",
            "purchasePrice": 3_000_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_create, StatusCode::CREATED);
    let asset_id = parse_uuid_field(&body_create["data"], "id")?;
    let unit_id = parse_uuid_field(&body_create["data"]["units"][0], "id")?;

    for forbidden_status in [
        LOAN_PENDING_STATUS_ID,
        LOAN_APPROVED_STATUS_ID,
        LOANED_STATUS_ID,
        LOAN_RETURNED_STATUS_ID,
        LOAN_REJECTED_STATUS_ID,
    ] {
        let (st_asset, b_asset) = send_json(
            &app,
            Method::POST,
            "/inventory/assets",
            Some("valid-token"),
            Some(json!({
                "name": "Invalid Status Asset",
                "quantity": 1,
                "categoryId": refs.category_electronics,
                "purchaseDate": "2026-02-01",
                "purchasePrice": 100_000,
                "locationId": refs.location_a,
                "statusId": forbidden_status,
                "conditionId": refs.condition_good
            })),
        )
        .await?;
        assert_eq!(st_asset, StatusCode::BAD_REQUEST);
        assert_eq!(b_asset["code"], "INVALID_UNIT_STATUS");

        let (st_add, b_add) = send_json(
            &app,
            Method::POST,
            &format!("/inventory/assets/{asset_id}/units"),
            Some("valid-token"),
            Some(json!({
                "quantity": 1,
                "conditionId": refs.condition_good,
                "statusId": forbidden_status,
                "locationId": refs.location_a
            })),
        )
        .await?;
        assert_eq!(st_add, StatusCode::BAD_REQUEST);
        assert_eq!(b_add["code"], "INVALID_UNIT_STATUS");

        let (st_patch, b_patch) = send_json(
            &app,
            Method::PATCH,
            &format!("/inventory/asset-units/{unit_id}"),
            Some("valid-token"),
            Some(json!({ "statusId": forbidden_status })),
        )
        .await?;
        assert_eq!(st_patch, StatusCode::BAD_REQUEST);
        assert_eq!(b_patch["code"], "INVALID_UNIT_STATUS");
    }

    let (st_custom_ok, body_custom_ok) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/asset-units/{unit_id}"),
        Some("valid-token"),
        Some(json!({ "statusId": custom_status_id })),
    )
    .await?;
    assert_eq!(st_custom_ok, StatusCode::OK);
    assert_eq!(body_custom_ok["data"]["version"], 2);
    assert_eq!(body_custom_ok["data"]["asset"]["id"], asset_id.to_string());

    sqlx::query("UPDATE inventory_asset_units SET status_id = $2 WHERE id = $1")
        .bind(unit_id)
        .bind(Uuid::parse_str(LOANED_STATUS_ID)?)
        .execute(&pool)
        .await?;

    let (st_locked, body_locked) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/asset-units/{unit_id}"),
        Some("valid-token"),
        Some(json!({ "statusId": AVAILABLE_STATUS_ID })),
    )
    .await?;
    assert_eq!(st_locked, StatusCode::CONFLICT);
    assert_eq!(body_locked["code"], "UNIT_STATUS_LOCKED");

    let (st_notes, body_notes) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/asset-units/{unit_id}"),
        Some("valid-token"),
        Some(json!({
            "notes": "Lensa perlu dibersihkan",
            "locationId": refs.location_b
        })),
    )
    .await?;
    assert_eq!(st_notes, StatusCode::OK);
    assert_eq!(body_notes["data"]["notes"], "Lensa perlu dibersihkan");
    assert_eq!(
        body_notes["data"]["locationId"],
        refs.location_b.to_string()
    );
    assert_eq!(body_notes["data"]["version"], 3);
    assert_eq!(body_notes["data"]["asset"]["id"], asset_id.to_string());

    let entries = audit.entries.lock().await;
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.action == "inventory-assets.update-unit")
            .count(),
        2
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_asset_blocks_loaned_units_and_cascades_soft_delete_hiding_orphans(
    pool: PgPool,
) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, audit, _) = make_app(pool.clone(), ALL_ASSET_PERMS);

    let (st, created) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Mikroskop",
            "quantity": 2,
            "assetNumber": "AST-REUSE-01",
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-04-01",
            "purchasePrice": 2_000_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let asset_id = parse_uuid_field(&created["data"], "id")?;
    let unit1_id = parse_uuid_field(&created["data"]["units"][0], "id")?;
    let unit2_id = parse_uuid_field(&created["data"]["units"][1], "id")?;

    sqlx::query("UPDATE inventory_asset_units SET status_id = $2 WHERE id = $1")
        .bind(unit1_id)
        .bind(Uuid::parse_str(LOAN_PENDING_STATUS_ID)?)
        .execute(&pool)
        .await?;

    let (st_del_asset_pending, b_del_asset_pending) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/assets/{asset_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_asset_pending, StatusCode::CONFLICT);
    assert_eq!(b_del_asset_pending["code"], "ASSET_HAS_BUSY_UNITS");

    sqlx::query("UPDATE inventory_asset_units SET status_id = $2 WHERE id = $1")
        .bind(unit1_id)
        .bind(Uuid::parse_str(LOANED_STATUS_ID)?)
        .execute(&pool)
        .await?;

    let (st_del_unit_loaned, b_del_unit_loaned) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/asset-units/{unit1_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_unit_loaned, StatusCode::CONFLICT);
    assert_eq!(b_del_unit_loaned["code"], "UNIT_BUSY");

    let (st_del_unit2, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/asset-units/{unit2_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_unit2, StatusCode::NO_CONTENT);

    sqlx::query("UPDATE inventory_asset_units SET status_id = $2 WHERE id = $1")
        .bind(unit1_id)
        .bind(Uuid::parse_str(AVAILABLE_STATUS_ID)?)
        .execute(&pool)
        .await?;

    let (st_del_asset, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/assets/{asset_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_asset, StatusCode::NO_CONTENT);

    let (st_get_deleted, _) = send_json(
        &app,
        Method::GET,
        &format!("/inventory/assets/{asset_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_get_deleted, StatusCode::NOT_FOUND);

    let (st_units, body_units) = send_json(
        &app,
        Method::GET,
        "/inventory/asset-units",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_units, StatusCode::OK);
    assert_eq!(body_units["data"].as_array().map(Vec::len), Some(0));

    let active_orphans: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM inventory_asset_units WHERE asset_id = $1 AND deleted_at IS NULL",
    )
    .bind(asset_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(active_orphans, 0);

    let (st_reuse, _) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Mikroskop Baru",
            "quantity": 1,
            "assetNumber": "AST-REUSE-01",
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-04-02",
            "purchasePrice": 2_100_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_reuse, StatusCode::CREATED);

    let entries = audit.entries.lock().await;
    let actions: Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
    assert!(actions.contains(&"inventory-assets.delete-unit"));
    assert!(actions.contains(&"inventory-assets.delete"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_assets_simultaneous_unit_filters_and_full_hydration_with_tie_breaker(
    pool: PgPool,
) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, _, _) = make_app(pool.clone(), ALL_ASSET_PERMS);

    let (st, created) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Switch Jaringan",
            "quantity": 1,
            "categoryId": refs.category_electronics,
            "brand": "MikroTik",
            "purchaseDate": "2026-01-01",
            "purchasePrice": 1_500_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let asset_id = parse_uuid_field(&created["data"], "id")?;

    let (st_add, _) = send_json(
        &app,
        Method::POST,
        &format!("/inventory/assets/{asset_id}/units"),
        Some("valid-token"),
        Some(json!({
            "quantity": 1,
            "conditionId": refs.condition_minor,
            "statusId": AVAILABLE_STATUS_ID,
            "locationId": refs.location_b
        })),
    )
    .await?;
    assert_eq!(st_add, StatusCode::CREATED);

    let (st_mismatch, body_mismatch) = send_json(
        &app,
        Method::GET,
        &format!(
            "/inventory/assets?locationId={}&conditionId={}",
            refs.location_a, refs.condition_minor
        ),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_mismatch, StatusCode::OK);
    assert_eq!(body_mismatch["meta"]["total"], 0);
    assert_eq!(body_mismatch["data"].as_array().map(Vec::len), Some(0));

    let (st_match, body_match) = send_json(
        &app,
        Method::GET,
        &format!(
            "/inventory/assets?locationId={}&conditionId={}",
            refs.location_a, refs.condition_good
        ),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_match, StatusCode::OK);
    assert_eq!(body_match["meta"]["total"], 1);
    assert_eq!(body_match["data"][0]["_count"]["units"], 2);
    assert_eq!(
        body_match["data"][0]["units"].as_array().map(Vec::len),
        Some(2)
    );

    let (st_all, body_all) = send_json(
        &app,
        Method::GET,
        "/inventory/assets?categoryId=all&locationId=all&statusId=all&conditionId=all&fundingSourceId=all&keyword=mikrotik",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(body_all["meta"]["total"], 1);

    let (st_bad_uuid, _) = send_json(
        &app,
        Method::GET,
        "/inventory/assets?locationId=not-a-uuid",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_bad_uuid, StatusCode::BAD_REQUEST);

    for idx in 1..=3 {
        let (st_extra, _) = send_json(
            &app,
            Method::POST,
            "/inventory/assets",
            Some("valid-token"),
            Some(json!({
                "name": format!("Router {idx}"),
                "quantity": 1,
                "categoryId": refs.category_electronics,
                "purchaseDate": "2026-01-01",
                "purchasePrice": 900_000,
                "locationId": refs.location_a,
                "statusId": AVAILABLE_STATUS_ID,
                "conditionId": refs.condition_good
            })),
        )
        .await?;
        assert_eq!(st_extra, StatusCode::CREATED);
    }

    sqlx::query("UPDATE inventory_assets SET created_at = '2026-06-01T00:00:00Z'")
        .execute(&pool)
        .await?;

    let expected_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM inventory_assets WHERE deleted_at IS NULL ORDER BY created_at DESC, id ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(expected_ids.len(), 4);

    let (st_p1, body_p1) = send_json(
        &app,
        Method::GET,
        "/inventory/assets?page=1&limit=2",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_p1, StatusCode::OK);
    let (st_p2, body_p2) = send_json(
        &app,
        Method::GET,
        "/inventory/assets?page=2&limit=2",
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
async fn list_asset_units_supports_lendable_and_search_ordered_by_name_unit_id(
    pool: PgPool,
) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, _, _) = make_app(pool.clone(), ALL_ASSET_PERMS);

    let non_lendable_status: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_statuses (code, name, allow_transactions, system_key) \
         VALUES ('RUSAK_LOCK', 'Dalam Perbaikan', false, NULL) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    let (st_z, _) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Zebra Speaker",
            "quantity": 2,
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-01-01",
            "purchasePrice": 1_000_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_major
        })),
    )
    .await?;
    assert_eq!(st_z, StatusCode::CREATED);

    let (st_a, _) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Alpha Audio",
            "quantity": 1,
            "barcode": "SPECIAL-ALPHA-BC",
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-01-01",
            "purchasePrice": 1_000_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_a, StatusCode::CREATED);

    let (st_nl, _) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Non Lendable Item",
            "quantity": 1,
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-01-01",
            "purchasePrice": 500_000,
            "locationId": refs.location_a,
            "statusId": non_lendable_status,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_nl, StatusCode::CREATED);

    let (st_del_parent, body_del_parent) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Deleted Parent",
            "quantity": 1,
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-01-01",
            "purchasePrice": 500_000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
        })),
    )
    .await?;
    assert_eq!(st_del_parent, StatusCode::CREATED);
    let del_parent_id = parse_uuid_field(&body_del_parent["data"], "id")?;
    sqlx::query("UPDATE inventory_assets SET deleted_at = now() WHERE id = $1")
        .bind(del_parent_id)
        .execute(&pool)
        .await?;

    let (st_lend, body_lend) = send_json(
        &app,
        Method::GET,
        "/inventory/asset-units?lendable=true",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_lend, StatusCode::OK);
    let lend_units = body_lend["data"].as_array().ok_or("missing data")?;
    assert_eq!(lend_units.len(), 3);
    assert_eq!(lend_units[0]["asset"]["name"], "Alpha Audio");
    assert_eq!(lend_units[1]["asset"]["name"], "Zebra Speaker");
    assert_eq!(lend_units[2]["asset"]["name"], "Zebra Speaker");
    let u1 = lend_units[1]["unitNumber"]
        .as_str()
        .ok_or("missing unitNumber")?;
    let u2 = lend_units[2]["unitNumber"]
        .as_str()
        .ok_or("missing unitNumber")?;
    assert!(u1 < u2);

    let (st_search, body_search) = send_json(
        &app,
        Method::GET,
        "/inventory/asset-units?search=special-alpha",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(body_search["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(body_search["data"][0]["barcode"], "SPECIAL-ALPHA-BC");

    let (st_all, body_all) = send_json(
        &app,
        Method::GET,
        "/inventory/asset-units",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(body_all["meta"]["total"], 4);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assets_auth_permissions_patch_fields_and_body_limit(pool: PgPool) -> TestResult {
    let refs = seed_refs(&pool).await?;
    let (app, audit, _) = make_app(pool.clone(), ALL_ASSET_PERMS);

    let (unauth_st, _) = send_json(&app, Method::GET, "/inventory/assets", None, None).await?;
    assert_eq!(unauth_st, StatusCode::UNAUTHORIZED);

    let (ro_app, _, _) = make_app(pool, &["inventory-assets.read"]);
    let (forbid_st, _) = send_json(
        &ro_app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Blocked",
            "categoryId": refs.category_electronics,
            "purchaseDate": "2026-01-01",
            "purchasePrice": 1000,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good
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
                .uri("/inventory/assets")
                .header("authorization", "Bearer valid-token")
                .header("content-type", "application/json")
                .header("content-length", oversized.len())
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(limit_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let (st_c, body_c) = send_json(
        &app,
        Method::POST,
        "/inventory/assets",
        Some("valid-token"),
        Some(json!({
            "name": "Monitor",
            "categoryId": refs.category_electronics,
            "brand": "Dell",
            "model": "U2422H",
            "purchaseDate": "2026-01-01",
            "purchasePrice": 3_500_000,
            "fundingSourceId": refs.funding_bos,
            "locationId": refs.location_a,
            "statusId": AVAILABLE_STATUS_ID,
            "conditionId": refs.condition_good,
            "notes": "Awal"
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let asset_id = parse_uuid_field(&body_c["data"], "id")?;

    let (st_p, body_p) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/assets/{asset_id}"),
        Some("valid-token"),
        Some(json!({
            "brand": null,
            "fundingSourceId": null,
            "imageUrl": "https://cdn.example/monitor.png",
            "name": "Monitor IPS"
        })),
    )
    .await?;
    assert_eq!(st_p, StatusCode::OK);
    assert_eq!(body_p["data"]["name"], "Monitor IPS");
    assert_eq!(body_p["data"]["brand"], Value::Null);
    assert_eq!(body_p["data"]["model"], "U2422H");
    assert_eq!(body_p["data"]["fundingSourceId"], Value::Null);
    assert_eq!(body_p["data"]["fundingSource"], Value::Null);
    assert_eq!(
        body_p["data"]["imageUrl"],
        "https://cdn.example/monitor.png"
    );
    assert_eq!(body_p["data"]["notes"], "Awal");
    assert_eq!(body_p["data"]["version"], 2);

    let entries = audit.entries.lock().await;
    assert!(
        entries
            .iter()
            .any(|e| e.action == "inventory-assets.update" && e.resource == "inventory-assets")
    );
    Ok(())
}

#[test]
fn assets_openapi_registers_all_9_paths_and_schemas() -> TestResult {
    let doc = build_openapi_document();
    let json = serde_json::to_value(doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    let assets_col = paths
        .get("/inventory/assets")
        .ok_or("missing /inventory/assets")?;
    assert!(assets_col.get("get").is_some());
    assert!(assets_col.get("post").is_some());

    let asset_item = paths
        .get("/inventory/assets/{id}")
        .ok_or("missing /inventory/assets/{id}")?;
    assert!(asset_item.get("get").is_some());
    assert!(asset_item.get("patch").is_some());
    assert!(asset_item.get("delete").is_some());

    let asset_units_add = paths
        .get("/inventory/assets/{id}/units")
        .ok_or("missing /inventory/assets/{id}/units")?;
    assert!(asset_units_add.get("post").is_some());

    let units_col = paths
        .get("/inventory/asset-units")
        .ok_or("missing /inventory/asset-units")?;
    assert!(units_col.get("get").is_some());

    let unit_item = paths
        .get("/inventory/asset-units/{id}")
        .ok_or("missing /inventory/asset-units/{id}")?;
    assert!(unit_item.get("patch").is_some());
    assert!(unit_item.get("delete").is_some());

    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    for schema in [
        "InventoryRefSummaryDto",
        "AssetUnitAssetRefDto",
        "InventoryAssetCountDto",
        "InventoryAssetUnitDto",
        "InventoryAssetDto",
        "CreateAssetInput",
        "UpdateAssetInput",
        "AddUnitsInput",
        "UpdateUnitInput",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
