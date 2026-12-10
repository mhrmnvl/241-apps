use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chrono::{Days, NaiveDate};
use chrono_tz::Asia::Jakarta;
use inventory_service::app::build_router;
use inventory_service::openapi::build_openapi_document;
use inventory_service::state::InventoryState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::middleware::DEFAULT_BODY_LIMIT_BYTES;
use platform_core::time::today_jakarta;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const AVAILABLE_STATUS_ID: &str = "10000000-0000-0000-0000-000000000001";
const LOAN_PENDING_STATUS_ID: &str = "10000000-0000-0000-0000-000000000002";
const LOAN_APPROVED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000003";
const LOANED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000004";
const LOAN_RETURNED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000005";
const LOAN_REJECTED_STATUS_ID: &str = "10000000-0000-0000-0000-000000000006";

struct ActorSpec {
    user_id: Uuid,
    permissions: Vec<String>,
}

struct StubIdentity {
    tokens: HashMap<String, ActorSpec>,
}

#[async_trait]
impl IdentityPort for StubIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let Some(actor) = self.tokens.get(access_token) else {
            return Ok(None);
        };
        Ok(Some(Identity {
            user_id: actor.user_id.to_string(),
            identifier: format!("user-{}@mts241", actor.user_id),
            session_id: "sess-dashboard".to_owned(),
            roles: vec![],
            permissions: actor.permissions.clone(),
        }))
    }
}

struct NoopAuditLog;

#[async_trait]
impl AuditLogClient for NoopAuditLog {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
        Ok(())
    }
}

fn make_actor(perms: &[&str]) -> ActorSpec {
    ActorSpec {
        user_id: Uuid::new_v4(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

fn make_app(pool: PgPool) -> Router {
    let tokens = HashMap::from([
        (
            "both".to_owned(),
            make_actor(&["inventory-assets.read", "inventory-loans.read"]),
        ),
        (
            "assets-only".to_owned(),
            make_actor(&["inventory-assets.read"]),
        ),
        (
            "loans-only".to_owned(),
            make_actor(&["inventory-loans.read"]),
        ),
    ]);
    build_router(InventoryState {
        pool,
        tz: Jakarta,
        identity: Arc::new(StubIdentity { tokens }),
        audit_log: Arc::new(NoopAuditLog),
    })
}

async fn send_get(
    app: &Router,
    uri: &str,
    bearer: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, body))
}

struct SeedRefs {
    category_id: Uuid,
    location_id: Uuid,
    cond_good: Uuid,
    cond_minor: Uuid,
    cond_major: Uuid,
    status_custom: Uuid,
}

async fn seed_refs(pool: &PgPool) -> Result<SeedRefs, Box<dyn std::error::Error>> {
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_categories WHERE code = 'ELECTRONICS'")
            .fetch_one(pool)
            .await?;
    let cond_good: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'GOOD'")
            .fetch_one(pool)
            .await?;
    let cond_minor: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'MINOR_DAMAGE'")
            .fetch_one(pool)
            .await?;
    let cond_major: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'MAJOR_DAMAGE'")
            .fetch_one(pool)
            .await?;
    let location_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_locations (code, name)
         VALUES ('GUDANG-DASH', 'Gudang Dasbor')
         RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let status_custom: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_statuses (code, name, allow_transactions)
         VALUES ('AUDIT_CHECK', 'Audit Khusus', false)
         RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    Ok(SeedRefs {
        category_id,
        location_id,
        cond_good,
        cond_minor,
        cond_major,
        status_custom,
    })
}

async fn insert_asset(
    pool: &PgPool,
    asset_number: &str,
    category_id: Uuid,
    deleted: bool,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_assets (
             asset_number, name, category_id, purchase_date, purchase_price, deleted_at
         ) VALUES (
             $1, $1, $2, '2026-01-15', 5000000, CASE WHEN $3 THEN now() ELSE NULL END
         )
         RETURNING id",
    )
    .bind(asset_number)
    .bind(category_id)
    .bind(deleted)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn insert_unit(
    pool: &PgPool,
    asset_id: Uuid,
    unit_number: &str,
    condition_id: Uuid,
    status_id: Uuid,
    location_id: Uuid,
    deleted: bool,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_asset_units (
             asset_id, unit_number, barcode, current_book_value,
             condition_id, status_id, location_id, deleted_at
         ) VALUES (
             $1, $2, $2, 5000000, $3, $4, $5, CASE WHEN $6 THEN now() ELSE NULL END
         )
         RETURNING id",
    )
    .bind(asset_id)
    .bind(unit_number)
    .bind(condition_id)
    .bind(status_id)
    .bind(location_id)
    .bind(deleted)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn insert_loan(
    pool: &PgPool,
    loan_number: &str,
    expected_return_date: NaiveDate,
    actual_return_date: Option<NaiveDate>,
    status_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query(
        "INSERT INTO inventory_loans (
             loan_number, requester_id, expected_return_date, actual_return_date,
             purpose, status_id
         ) VALUES ($1, $2, $3, $4, 'Pengujian dasbor pinjaman', $5)",
    )
    .bind(loan_number)
    .bind(Uuid::new_v4())
    .bind(expected_return_date)
    .bind(actual_return_date)
    .bind(status_id)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn asset_dashboard_groups_active_units_and_excludes_soft_deleted_assets_and_units(
    pool: PgPool,
) -> TestResult {
    let app = make_app(pool.clone());

    let (st_empty, empty_body) =
        send_get(&app, "/inventory/dashboard/assets", Some("assets-only")).await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(
        empty_body["data"],
        json!({ "total": 0, "byStatus": [], "byCondition": [] })
    );

    let refs = seed_refs(&pool).await?;
    let available = Uuid::parse_str(AVAILABLE_STATUS_ID)?;
    let loaned = Uuid::parse_str(LOANED_STATUS_ID)?;

    let active_asset = insert_asset(&pool, "AST-DASH-A", refs.category_id, false).await?;
    insert_unit(
        &pool,
        active_asset,
        "AST-DASH-A-01",
        refs.cond_good,
        available,
        refs.location_id,
        false,
    )
    .await?;
    insert_unit(
        &pool,
        active_asset,
        "AST-DASH-A-02",
        refs.cond_minor,
        available,
        refs.location_id,
        false,
    )
    .await?;
    insert_unit(
        &pool,
        active_asset,
        "AST-DASH-A-03",
        refs.cond_good,
        loaned,
        refs.location_id,
        false,
    )
    .await?;
    insert_unit(
        &pool,
        active_asset,
        "AST-DASH-A-04",
        refs.cond_major,
        loaned,
        refs.location_id,
        true,
    )
    .await?;

    let deleted_asset = insert_asset(&pool, "AST-DASH-DEL", refs.category_id, true).await?;
    insert_unit(
        &pool,
        deleted_asset,
        "AST-DASH-DEL-01",
        refs.cond_good,
        available,
        refs.location_id,
        false,
    )
    .await?;
    insert_unit(
        &pool,
        deleted_asset,
        "AST-DASH-DEL-02",
        refs.cond_minor,
        loaned,
        refs.location_id,
        true,
    )
    .await?;

    let second_active = insert_asset(&pool, "AST-DASH-C", refs.category_id, false).await?;
    insert_unit(
        &pool,
        second_active,
        "AST-DASH-C-01",
        refs.cond_minor,
        refs.status_custom,
        refs.location_id,
        false,
    )
    .await?;

    let single_pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with((*pool.connect_options()).clone())
        .await?;
    let single_app = make_app(single_pool.clone());

    let (st, body) = send_get(
        &single_app,
        "/inventory/dashboard/assets",
        Some("assets-only"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!({
            "total": 4,
            "byStatus": [
                { "name": "Audit Khusus", "total": 1 },
                { "name": "Available", "total": 2 },
                { "name": "Loaned", "total": 1 }
            ],
            "byCondition": [
                { "name": "Baik", "total": 2 },
                { "name": "Rusak Ringan", "total": 2 }
            ]
        })
    );

    single_pool.close().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn loan_dashboard_counts_only_loan_approved_active_and_jakarta_overdue(
    pool: PgPool,
) -> TestResult {
    let app = make_app(pool.clone());

    let (st_empty, empty_body) =
        send_get(&app, "/inventory/dashboard/loans", Some("loans-only")).await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(empty_body["data"], json!({ "active": 0, "overdue": 0 }));

    let today = today_jakarta(Jakarta);
    let yesterday = today
        .checked_sub_days(Days::new(1))
        .ok_or("failed to compute yesterday")?;
    let pending = Uuid::parse_str(LOAN_PENDING_STATUS_ID)?;
    let approved = Uuid::parse_str(LOAN_APPROVED_STATUS_ID)?;
    let loaned = Uuid::parse_str(LOANED_STATUS_ID)?;
    let returned = Uuid::parse_str(LOAN_RETURNED_STATUS_ID)?;
    let rejected = Uuid::parse_str(LOAN_REJECTED_STATUS_ID)?;

    insert_loan(&pool, "LN-DASH-0001", yesterday, None, pending).await?;
    insert_loan(&pool, "LN-DASH-0002", yesterday, None, rejected).await?;
    insert_loan(&pool, "LN-DASH-0003", yesterday, Some(today), returned).await?;
    insert_loan(&pool, "LN-DASH-0004", yesterday, None, loaned).await?;
    insert_loan(&pool, "LN-DASH-0005", yesterday, Some(today), approved).await?;
    insert_loan(&pool, "LN-DASH-0006", yesterday, None, approved).await?;
    insert_loan(&pool, "LN-DASH-0007", today, None, approved).await?;

    let (st, body) = send_get(&app, "/inventory/dashboard/loans", Some("loans-only")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"], json!({ "active": 2, "overdue": 1 }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_enforces_auth_permissions_body_limit_and_openapi(pool: PgPool) -> TestResult {
    let app = make_app(pool);

    let (st_a401, _) = send_get(&app, "/inventory/dashboard/assets", None).await?;
    assert_eq!(st_a401, StatusCode::UNAUTHORIZED);

    let (st_l401, _) = send_get(&app, "/inventory/dashboard/loans", None).await?;
    assert_eq!(st_l401, StatusCode::UNAUTHORIZED);

    let (st_a403, _) = send_get(&app, "/inventory/dashboard/assets", Some("loans-only")).await?;
    assert_eq!(st_a403, StatusCode::FORBIDDEN);

    let (st_l403, _) = send_get(&app, "/inventory/dashboard/loans", Some("assets-only")).await?;
    assert_eq!(st_l403, StatusCode::FORBIDDEN);

    let oversized = vec![b'x'; DEFAULT_BODY_LIMIT_BYTES + 1];
    let limit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/inventory/dashboard/assets")
                .header("authorization", "Bearer assets-only")
                .header("content-length", oversized.len())
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(limit_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let doc = build_openapi_document();
    let json = serde_json::to_value(doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    assert!(
        paths
            .get("/inventory/dashboard/assets")
            .and_then(|p| p.get("get"))
            .is_some()
    );
    assert!(
        paths
            .get("/inventory/dashboard/loans")
            .and_then(|p| p.get("get"))
            .is_some()
    );

    let op_count: usize = paths
        .values()
        .filter_map(Value::as_object)
        .map(serde_json::Map::len)
        .sum();
    assert_eq!(op_count, 43);

    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    for schema in [
        "InventoryNamedTotalDto",
        "AssetDashboardDto",
        "LoanDashboardDto",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
