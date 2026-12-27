use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_LENGTH;
use axum::http::{Request, StatusCode};
use inventory_service::app::build_router;
use inventory_service::config::InventoryConfig;
use inventory_service::openapi::build_openapi_document;
use inventory_service::state::InventoryState;
use jiff::tz::TimeZone;
use serde_json::Value;
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::auth::HasIdentityPort;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::middleware::DEFAULT_BODY_LIMIT_BYTES;
use service_kit::service_client::ServiceClient;
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 17] = [
    "inventory_categories",
    "inventory_locations",
    "inventory_conditions",
    "inventory_statuses",
    "inventory_funding_sources",
    "inventory_assets",
    "inventory_asset_units",
    "inventory_transaction_types",
    "inventory_histories",
    "approval_workflows",
    "approval_steps",
    "approval_instances",
    "approval_logs",
    "inventory_loans",
    "inventory_loan_items",
    "inventory_asset_counters",
    "inventory_loan_counters",
];

fn build_test_state(pool: PgPool) -> Result<InventoryState, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    Ok(InventoryState {
        pool,
        tz: TimeZone::get("Asia/Jakarta")?,
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            "http://127.0.0.1:3000",
            "prov-token".to_owned(),
            IdentityCacheConfig::default(),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            "http://127.0.0.1:3000",
            "prov-token".to_owned(),
            Duration::from_secs(3),
        )),
    })
}

fn assert_pg_sqlstate(err: &sqlx::Error, expected: &str) {
    let actual = match err {
        sqlx::Error::Database(db_err) => db_err.code(),
        _ => None,
    };
    assert_eq!(actual.as_deref(), Some(expected));
}

async fn assert_expected_tables(pool: &PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(pool)
    .await?;
    let table_set: HashSet<&str> = tables.iter().map(String::as_str).collect();
    for expected in EXPECTED_TABLES {
        assert!(table_set.contains(expected), "missing table {expected}");
    }
    Ok(())
}

async fn assert_seeded_statuses(pool: &PgPool) -> TestResult {
    let rows: Vec<(Uuid, String, bool, Option<String>)> = sqlx::query_as(
        "SELECT id, code, allow_transactions, system_key FROM inventory_statuses ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    assert_eq!(rows.len(), 7);
    let expected = [
        ("10000000-0000-0000-0000-000000000001", "AVAILABLE", true),
        (
            "10000000-0000-0000-0000-000000000002",
            "LOAN_PENDING",
            false,
        ),
        (
            "10000000-0000-0000-0000-000000000003",
            "LOAN_APPROVED",
            false,
        ),
        ("10000000-0000-0000-0000-000000000004", "LOANED", false),
        (
            "10000000-0000-0000-0000-000000000005",
            "LOAN_RETURNED",
            false,
        ),
        (
            "10000000-0000-0000-0000-000000000006",
            "LOAN_REJECTED",
            false,
        ),
        (
            "10000000-0000-0000-0000-000000000007",
            "LOAN_CANCELLED",
            false,
        ),
    ];
    for ((id, code, allow_tx, sys_key), (exp_uuid, exp_code, exp_tx)) in rows.iter().zip(expected) {
        assert_eq!(*id, Uuid::parse_str(exp_uuid)?);
        assert_eq!(code, exp_code);
        assert_eq!(*allow_tx, exp_tx);
        assert_eq!(sys_key.as_deref(), Some(exp_code));
    }
    Ok(())
}

async fn assert_seeded_transaction_types(pool: &PgPool) -> TestResult {
    let rows: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT id, code, direction FROM inventory_transaction_types ORDER BY id")
            .fetch_all(pool)
            .await?;
    assert_eq!(rows.len(), 3);
    let expected = [
        ("20000000-0000-0000-0000-000000000001", "TX-LOAN-OUT", "OUT"),
        ("20000000-0000-0000-0000-000000000002", "TX-LOAN-IN", "IN"),
        (
            "20000000-0000-0000-0000-000000000003",
            "TX-LOAN-CANCEL",
            "NONE",
        ),
    ];
    for ((id, code, direction), (exp_uuid, exp_code, exp_dir)) in rows.iter().zip(expected) {
        assert_eq!(*id, Uuid::parse_str(exp_uuid)?);
        assert_eq!(code, exp_code);
        assert_eq!(direction, exp_dir);
    }
    Ok(())
}

async fn assert_seeded_catalog_refs(pool: &PgPool) -> TestResult {
    let categories: Vec<String> =
        sqlx::query_scalar("SELECT code FROM inventory_categories ORDER BY code")
            .fetch_all(pool)
            .await?;
    assert_eq!(
        categories,
        vec![
            "BOOKS",
            "ELECTRONICS",
            "FURNITURE",
            "LABORATORY",
            "OFFICE",
            "SPORTS",
            "VEHICLES"
        ]
    );
    let conds: Vec<(String, bool)> =
        sqlx::query_as("SELECT code, is_usable FROM inventory_conditions ORDER BY code")
            .fetch_all(pool)
            .await?;
    assert_eq!(conds.len(), 3);
    let cond_map: HashMap<String, bool> = conds.into_iter().collect();
    assert_eq!(cond_map.get("GOOD"), Some(&true));
    assert_eq!(cond_map.get("MINOR_DAMAGE"), Some(&true));
    assert_eq!(cond_map.get("MAJOR_DAMAGE"), Some(&false));
    let sources: Vec<String> =
        sqlx::query_scalar("SELECT code FROM inventory_funding_sources ORDER BY code")
            .fetch_all(pool)
            .await?;
    assert_eq!(
        sources,
        vec!["BOS", "COMMITTEE", "FOUNDATION", "GOVERNMENT", "GRANT"]
    );
    Ok(())
}

async fn assert_asset_soft_delete_and_constraints(pool: &PgPool) -> TestResult {
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_categories WHERE code = 'ELECTRONICS'")
            .fetch_one(pool)
            .await?;
    let first_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_assets (asset_number, name, category_id, purchase_date, purchase_price) \
         VALUES ('AST-TEST-001', 'Proyektor', $1, '2026-01-15', 5000000) RETURNING id",
    )
    .bind(category_id)
    .fetch_one(pool)
    .await?;
    let dup_err = sqlx::query(
        "INSERT INTO inventory_assets (asset_number, name, category_id, purchase_date, purchase_price) \
         VALUES ('AST-TEST-001', 'Proyektor Lain', $1, '2026-01-16', 5000000)",
    )
    .bind(category_id)
    .execute(pool)
    .await
    .err()
    .ok_or("expected active duplicate asset_number to fail")?;
    assert_pg_sqlstate(&dup_err, "23505");

    sqlx::query("UPDATE inventory_assets SET deleted_at = now() WHERE id = $1")
        .bind(first_id)
        .execute(pool)
        .await?;
    sqlx::query(
        "INSERT INTO inventory_assets (asset_number, name, category_id, purchase_date, purchase_price) \
         VALUES ('AST-TEST-001', 'Proyektor Pengganti', $1, '2026-01-17', 5500000)",
    )
    .bind(category_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn assert_category_check_and_workflow_partial_unique(pool: &PgPool) -> TestResult {
    let bad_bps = sqlx::query(
        "INSERT INTO inventory_categories (code, name, depreciation_rate_bps) VALUES ('BAD', 'Bad', 10001)",
    )
    .execute(pool)
    .await
    .err()
    .ok_or("expected depreciation_rate_bps = 10001 to violate CHECK")?;
    assert_pg_sqlstate(&bad_bps, "23514");

    sqlx::query(
        "INSERT INTO approval_workflows (name, target_entity, is_active) VALUES ('WF Inactive', 'InventoryLoan', false)",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO approval_workflows (name, target_entity, is_active) VALUES ('WF Active 1', 'InventoryLoan', true)",
    )
    .execute(pool)
    .await?;
    let second_active = sqlx::query(
        "INSERT INTO approval_workflows (name, target_entity, is_active) VALUES ('WF Active 2', 'InventoryLoan', true)",
    )
    .execute(pool)
    .await
    .err()
    .ok_or("expected second active workflow for InventoryLoan to fail")?;
    assert_pg_sqlstate(&second_active, "23505");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schema_seeds_reference_data_and_enforces_partial_uniques(pool: PgPool) -> TestResult {
    assert_expected_tables(&pool).await?;
    assert_seeded_statuses(&pool).await?;
    assert_seeded_transaction_types(&pool).await?;
    assert_seeded_catalog_refs(&pool).await?;
    assert_asset_soft_delete_and_constraints(&pool).await?;
    assert_category_check_and_workflow_partial_unique(&pool).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn health_endpoint_returns_200_and_enforces_body_limit(pool: PgPool) -> TestResult {
    let state = build_test_state(pool)?;
    let _identity = state.identity_port();
    let app = build_router(state);

    let resp = app
        .clone()
        .oneshot(Request::get("/health").body(Body::empty())?)
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));
    let body = to_bytes(resp.into_body(), 64 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&body)?;
    assert_eq!(parsed["status"], "ok");
    assert_eq!(parsed["info"]["database"]["status"], "up");

    let oversized = vec![b'a'; DEFAULT_BODY_LIMIT_BYTES + 1];
    let limited_resp = app
        .oneshot(
            Request::get("/health")
                .header(CONTENT_LENGTH, oversized.len())
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(limited_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn migrate_cli_succeeds_with_only_database_url(pool: PgPool) -> TestResult {
    let base_url = std::env::var("DATABASE_URL")?;
    let db_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    let prefix = base_url
        .rsplit_once('/')
        .map(|(head, _)| head)
        .ok_or("invalid DATABASE_URL")?;
    let isolated_url = format!("{prefix}/{db_name}");

    let status = Command::new(env!("CARGO_BIN_EXE_inventory-service"))
        .env_clear()
        .env("DATABASE_URL", isolated_url)
        .arg("--migrate")
        .status()?;
    assert!(
        status.success(),
        "--migrate should succeed with only DATABASE_URL"
    );
    Ok(())
}

#[test]
fn config_from_env_uses_default_port_3300() -> TestResult {
    if std::env::var("INVENTORY_CONFIG_CHILD").as_deref() == Ok("1") {
        let cfg = InventoryConfig::from_env()?;
        assert_eq!(cfg.platform.port, 3300);
        assert_eq!(cfg.platform.tokio_worker_threads, 1);
        assert_eq!(cfg.platform.school_time_zone, jakarta_tz());
        return Ok(());
    }
    let exe = std::env::current_exe()?;
    let mut cmd = Command::new(exe);
    cmd.arg("--exact")
        .arg("config_from_env_uses_default_port_3300")
        .arg("--nocapture")
        .env_clear()
        .env("INVENTORY_CONFIG_CHILD", "1")
        .env(
            "DATABASE_URL",
            "postgresql://mts241:mts241@127.0.0.1:5433/inventory",
        )
        .env("IDENTITY_SERVICE_URL", "http://127.0.0.1:3000")
        .env("PROVISIONING_SERVICE_TOKEN", "9e8f7a6b".repeat(8));
    if let Ok(path) = std::env::var("LD_LIBRARY_PATH") {
        cmd.env("LD_LIBRARY_PATH", path);
    }
    let out = cmd.output()?;
    assert!(
        out.status.success(),
        "child failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[test]
fn openapi_document_has_expected_metadata_and_platform_schemas() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.title, "241 Inventory Service API");
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    let json = serde_json::to_value(doc)?;
    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing components.schemas")?;
    for expected in [
        "ErrorEnvelope",
        "PaginationMeta",
        "SortOrder",
        "HealthResponse",
        "HealthInfo",
        "HealthStatusDetail",
    ] {
        assert!(schemas.contains_key(expected), "missing schema {expected}");
    }
    Ok(())
}
