mod shared;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use shared::make_app;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PERMISSIONS: &[&str] = &[
    "inventory-approvals.update",
    "inventory-loans.create",
    "inventory-loans.read",
];

async fn send(
    app: &Router,
    uri: &str,
    body: &Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("authorization", "Bearer valid-token")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

async fn seed_unit(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "WITH place AS (
             INSERT INTO inventory_locations (code, name) VALUES ('GUDANG', 'Gudang') RETURNING id
         ), asset AS (
             INSERT INTO inventory_assets (
                 asset_number, name, category_id, purchase_date, purchase_price, next_unit_seq
             )
             SELECT 'AST-BATAL', 'Proyektor', id, '2026-01-15', 5000000, 1
             FROM inventory_categories WHERE code = 'ELECTRONICS'
             RETURNING id
         )
         INSERT INTO inventory_asset_units (
             asset_id, unit_number, current_book_value, condition_id, status_id, location_id
         )
         SELECT asset.id, 'AST-BATAL-1', 5000000, c.id, s.id, place.id
         FROM asset, place, inventory_conditions c, inventory_statuses s
         WHERE c.code = 'GOOD' AND s.system_key = 'AVAILABLE'
         RETURNING id",
    )
    .fetch_one(pool)
    .await
}

async fn seed_workflow(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH workflow AS (
             INSERT INTO approval_workflows (name, target_entity)
             VALUES ('Alur Peminjaman', 'InventoryLoan') RETURNING id
         )
         INSERT INTO approval_steps (workflow_id, step_sequence, approver_role_code)
         SELECT id, 1, 'VICE_PRINCIPAL_FACILITIES' FROM workflow",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn borrow(app: &Router, unit: Uuid) -> Result<Value, Box<dyn std::error::Error>> {
    let input = json!({
        "expectedReturnDate": "2099-12-20", "purpose": "Rapat", "unitIds": [unit]
    });
    let (status, body) = send(app, "/inventory/loans", &input).await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    Ok(body["data"].clone())
}

fn cancel_uri(loan: &Value) -> String {
    format!(
        "/inventory/loans/{}/cancel",
        loan["id"].as_str().unwrap_or_default()
    )
}

#[sqlx::test(migrations = "./migrations")]
async fn the_borrower_cancels_a_waiting_loan_and_the_unit_is_free_again(
    pool: PgPool,
) -> TestResult {
    let unit = seed_unit(&pool).await?;
    seed_workflow(&pool).await?;
    let (borrower, audit, _) = make_app(pool.clone(), PERMISSIONS);
    let loan = borrow(&borrower, unit).await?;
    assert_eq!(loan["status"]["systemKey"], "LOAN_PENDING");

    let (status, body) = send(&borrower, &cancel_uri(&loan), &Value::Null).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["status"]["systemKey"], "LOAN_CANCELLED");
    assert_eq!(body["data"]["status"]["name"], "Dibatalkan");

    let (unit_status, code, note): (String, String, String) = sqlx::query_as(
        "SELECT s.system_key, t.code, h.note
         FROM inventory_asset_units u
         JOIN inventory_statuses s ON s.id = u.status_id
         JOIN inventory_histories h ON h.unit_id = u.id
         JOIN inventory_transaction_types t ON t.id = h.transaction_type_id",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(unit_status, "AVAILABLE");
    assert_eq!(code, "TX-LOAN-CANCEL");
    assert_eq!(note, "Peminjaman dibatalkan oleh peminjam");
    let actions: Vec<String> = audit
        .entries
        .lock()
        .await
        .iter()
        .map(|entry| entry.action.clone())
        .collect();
    assert!(actions.contains(&"inventory-loans.cancel".to_owned()));

    let instance = loan["workflowInstanceId"].as_str().ok_or("no instance")?;
    let (approver, _, _) = make_app(pool.clone(), PERMISSIONS);
    let uri = format!("/inventory/approvals/{instance}/action");
    let (status, refused) = send(&approver, &uri, &json!({ "action": "APPROVE" })).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refused["code"], "APPROVAL_NOT_PENDING");

    borrow(&borrower, unit).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn nobody_else_cancels_the_loan(pool: PgPool) -> TestResult {
    let unit = seed_unit(&pool).await?;
    seed_workflow(&pool).await?;
    let (borrower, _, _) = make_app(pool.clone(), PERMISSIONS);
    let loan = borrow(&borrower, unit).await?;

    let (other, _, _) = make_app(pool.clone(), PERMISSIONS);
    let (status, refused) = send(&other, &cancel_uri(&loan), &Value::Null).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(refused["code"], "LOAN_REQUESTER_ONLY");

    let (reader, _, _) = make_app(pool.clone(), &["inventory-loans.read"]);
    let (status, _) = send(&reader, &cancel_uri(&loan), &Value::Null).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let missing = format!("/inventory/loans/{}/cancel", Uuid::new_v4());
    let (status, refused) = send(&borrower, &missing, &Value::Null).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(refused["code"], "ASSET_LOAN_NOT_FOUND");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_approved_or_cancelled_loan_is_not_cancelled(pool: PgPool) -> TestResult {
    let unit = seed_unit(&pool).await?;
    let (borrower, _, _) = make_app(pool.clone(), PERMISSIONS);
    let approved = borrow(&borrower, unit).await?;
    assert_eq!(approved["status"]["systemKey"], "LOAN_APPROVED");
    let (status, refused) = send(&borrower, &cancel_uri(&approved), &Value::Null).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refused["code"], "APPROVAL_NOT_PENDING");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_approval_and_a_cancel_at_the_same_moment_have_one_winner(pool: PgPool) -> TestResult {
    let unit = seed_unit(&pool).await?;
    seed_workflow(&pool).await?;
    let (borrower, _, _) = make_app(pool.clone(), PERMISSIONS);
    let (approver, _, _) = make_app(pool.clone(), PERMISSIONS);
    let loan = borrow(&borrower, unit).await?;
    let instance = loan["workflowInstanceId"].as_str().ok_or("no instance")?;
    let approve_uri = format!("/inventory/approvals/{instance}/action");
    let (cancel_uri, nothing) = (cancel_uri(&loan), Value::Null);
    let approve = json!({ "action": "APPROVE" });

    let (cancelled, approved) = tokio::join!(
        send(&borrower, &cancel_uri, &nothing),
        send(&approver, &approve_uri, &approve)
    );
    let mut answers = [cancelled?.0, approved?.0];
    answers.sort();
    assert_eq!(answers, [StatusCode::OK, StatusCode::CONFLICT]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_statuses_people_read_are_in_indonesian(pool: PgPool) -> TestResult {
    let names: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM inventory_statuses
         UNION ALL SELECT name FROM inventory_transaction_types
         ORDER BY name",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        names,
        [
            "Dibatalkan",
            "Dikembalikan",
            "Dipinjam",
            "Disetujui",
            "Ditolak",
            "Menunggu Persetujuan",
            "Pembatalan Pinjaman",
            "Peminjaman",
            "Pengembalian",
            "Tersedia",
        ]
    );
    Ok(())
}
