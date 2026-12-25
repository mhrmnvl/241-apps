use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use inventory_service::app::build_router;
use inventory_service::state::InventoryState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::time::{jakarta_tz, today_jakarta};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct StaffIdentity;

#[async_trait]
impl IdentityPort for StaffIdentity {
    async fn resolve(&self, _access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(Some(Identity {
            user_id: "0195f2ea-0000-7000-8000-0000000000aa".to_owned(),
            username: "inventory-staff@mts241".to_owned(),
            session_id: "sess-input".to_owned(),
            roles: vec![],
            permissions: [
                "inventory-assets.read",
                "inventory-loans.read",
                "inventory-loans.create",
                "inventory-approvals.read",
            ]
            .map(str::to_owned)
            .to_vec(),
        }))
    }
}

struct SilentAuditLog;

#[async_trait]
impl AuditLogClient for SilentAuditLog {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
        Ok(())
    }
}

fn app(pool: &PgPool) -> Router {
    build_router(InventoryState {
        pool: pool.clone(),
        tz: jakarta_tz(),
        identity: Arc::new(StaffIdentity),
        audit_log: Arc::new(SilentAuditLog),
    })
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let payload = match body {
        Some(value) => Body::from(serde_json::to_vec(&value)?),
        None => Body::empty(),
    };
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", "Bearer staff")
        .header("content-type", "application/json")
        .body(payload)?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
    Ok((
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    ))
}

async fn insert_asset(
    pool: &PgPool,
    asset_number: &str,
    unit_status_ids: &[&str],
) -> Result<Vec<Uuid>, Box<dyn std::error::Error>> {
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_assets (
             asset_number, name, category_id, purchase_date, purchase_price, next_unit_seq
         )
         SELECT $1, 'Kursi Kelas', id, '2026-01-15', 250000, 0
         FROM inventory_categories WHERE code = 'ELECTRONICS'
         RETURNING id",
    )
    .bind(asset_number)
    .fetch_one(pool)
    .await?;
    let location_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_locations (code, name) VALUES ($1, 'Ruang Kelas') RETURNING id",
    )
    .bind(asset_number)
    .fetch_one(pool)
    .await?;
    let mut unit_ids = Vec::new();
    for (index, status_id) in unit_status_ids.iter().enumerate() {
        unit_ids.push(
            sqlx::query_scalar(
                "INSERT INTO inventory_asset_units (
                     asset_id, unit_number, current_book_value, condition_id, status_id, location_id
                 )
                 SELECT $1, $2, 250000, id, $3, $4
                 FROM inventory_conditions WHERE code = 'GOOD'
                 RETURNING id",
            )
            .bind(asset_id)
            .bind(format!("{asset_number}-{index}"))
            .bind(Uuid::parse_str(status_id)?)
            .bind(location_id)
            .fetch_one(pool)
            .await?,
        );
    }
    Ok(unit_ids)
}

const AVAILABLE: &str = "10000000-0000-0000-0000-000000000001";
const LOANED: &str = "10000000-0000-0000-0000-000000000004";

#[sqlx::test(migrations = "./migrations")]
async fn the_asset_list_counts_units_and_can_leave_them_out(pool: PgPool) -> TestResult {
    let units = insert_asset(
        &pool,
        "AST-COUNT",
        &[AVAILABLE, AVAILABLE, LOANED, AVAILABLE],
    )
    .await?;
    insert_asset(&pool, "AST-EMPTY", &[]).await?;
    sqlx::query("UPDATE inventory_asset_units SET deleted_at = now() WHERE id = $1")
        .bind(units[3])
        .execute(&pool)
        .await?;
    let app = app(&pool);

    let uri = "/inventory/assets?keyword=AST-COUNT";
    let (status, full) = send(&app, Method::GET, uri, None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(full["data"][0]["units"].as_array().map(Vec::len), Some(3));
    assert_eq!(
        full["data"][0]["_count"],
        json!({ "units": 3, "available": 2 })
    );

    let (status, light) = send(
        &app,
        Method::GET,
        "/inventory/assets?includeUnits=false",
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(light["meta"]["total"], 2);
    let rows = light["data"].as_array().ok_or("missing rows")?;
    for (number, count) in [
        ("AST-COUNT", json!({ "units": 3, "available": 2 })),
        ("AST-EMPTY", json!({ "units": 0, "available": 0 })),
    ] {
        let row = rows
            .iter()
            .find(|row| row["assetNumber"] == number)
            .ok_or("missing asset")?;
        assert_eq!(row["units"], json!([]));
        assert_eq!(row["_count"], count);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_filter_that_is_not_an_id_names_the_field(pool: PgPool) -> TestResult {
    let app = app(&pool);
    for (uri, field) in [
        ("/inventory/assets?categoryId=x", "categoryId"),
        ("/inventory/assets?locationId=x", "locationId"),
        ("/inventory/assets?statusId=x", "statusId"),
        ("/inventory/assets?conditionId=x", "conditionId"),
        ("/inventory/assets?fundingSourceId=x", "fundingSourceId"),
        ("/inventory/loans?statusId=x", "statusId"),
        ("/inventory/loans?requesterId=x", "requesterId"),
        ("/inventory/histories?unitId=x", "unitId"),
    ] {
        let (status, body) = send(&app, Method::GET, uri, None).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(body["code"], "INVALID_FILTER", "{uri}");
        assert_eq!(body["data"]["field"], field, "{uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_loan_request_must_be_reasonable(pool: PgPool) -> TestResult {
    let units = insert_asset(&pool, "AST-LOAN", &[AVAILABLE]).await?;
    let app = app(&pool);
    let today = today_jakarta(&jakarta_tz());
    let loan = |date: String, purpose: String, unit_ids: Vec<Uuid>| json!({ "expectedReturnDate": date, "purpose": purpose, "unitIds": unit_ids });
    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    for (body, code) in [
        (
            loan(
                today.yesterday()?.to_string(),
                "Rapat".to_owned(),
                units.clone(),
            ),
            "RETURN_DATE_IN_PAST",
        ),
        (
            loan(today.to_string(), "a".repeat(501), units.clone()),
            "FIELD_TOO_LONG",
        ),
        (
            loan(today.to_string(), "Rapat".to_owned(), too_many),
            "UNIT_COUNT_OUT_OF_RANGE",
        ),
    ] {
        let (status, refusal) = send(&app, Method::POST, "/inventory/loans", Some(body)).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{code}");
        assert_eq!(refusal["code"], code);
    }
    let body = loan(today.to_string(), "Rapat".to_owned(), units);
    let (status, _) = send(&app, Method::POST, "/inventory/loans", Some(body)).await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn pending_approvals_come_in_pages(pool: PgPool) -> TestResult {
    let units = insert_asset(&pool, "AST-PAGE", &[AVAILABLE, AVAILABLE, AVAILABLE]).await?;
    sqlx::query(
        "WITH workflow AS (
             INSERT INTO approval_workflows (name, target_entity, is_active)
             VALUES ('Alur Peminjaman', 'InventoryLoan', true) RETURNING id
         )
         INSERT INTO approval_steps (workflow_id, step_sequence, approver_role_code, is_mandatory)
         SELECT id, 1, 'INVENTORY_ADMIN', true FROM workflow",
    )
    .execute(&pool)
    .await?;
    let app = app(&pool);
    let today = today_jakarta(&jakarta_tz()).to_string();
    let mut newest = Value::Null;
    for unit in units {
        let body = json!({ "expectedReturnDate": today, "purpose": "Rapat", "unitIds": [unit] });
        let (status, loan) = send(&app, Method::POST, "/inventory/loans", Some(body)).await?;
        assert_eq!(status, StatusCode::CREATED);
        newest = loan["data"]["id"].clone();
    }

    let (status, first) = send(&app, Method::GET, "/inventory/approvals?limit=2", None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["meta"], json!({ "total": 3, "page": 1, "limit": 2 }));
    assert_eq!(first["data"].as_array().map(Vec::len), Some(2));
    assert_eq!(first["data"][0]["referenceId"], newest);

    let uri = "/inventory/approvals?limit=2&page=2&roleCode=inventory_admin";
    let (_, second) = send(&app, Method::GET, uri, None).await?;
    assert_eq!(second["meta"]["total"], 3);
    assert_eq!(second["data"].as_array().map(Vec::len), Some(1));

    let uri = "/inventory/approvals?roleCode=OTHER";
    let (_, none) = send(&app, Method::GET, uri, None).await?;
    assert_eq!(none["meta"]["total"], 0);
    Ok(())
}
