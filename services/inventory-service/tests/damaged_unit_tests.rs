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
    "inventory-assets.read",
    "inventory-loans.read",
    "inventory-loans.create",
    "inventory-loans.update",
];

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: &Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(method)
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
             SELECT 'AST-RUSAK', 'Proyektor', id, '2026-01-15', 5000000, 1
             FROM inventory_categories WHERE code = 'ELECTRONICS'
             RETURNING id
         )
         INSERT INTO inventory_asset_units (
             asset_id, unit_number, current_book_value, condition_id, status_id, location_id
         )
         SELECT asset.id, 'AST-RUSAK-1', 5000000, c.id, s.id, place.id
         FROM asset, place, inventory_conditions c, inventory_statuses s
         WHERE c.code = 'GOOD' AND s.system_key = 'AVAILABLE'
         RETURNING id",
    )
    .fetch_one(pool)
    .await
}

async fn available_units(app: &Router) -> Result<Value, Box<dyn std::error::Error>> {
    let (_, assets) = send(app, Method::GET, "/inventory/assets", &Value::Null).await?;
    Ok(assets["data"][0]["_count"]["available"].clone())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_unit_returned_beyond_use_is_not_lent_again(pool: PgPool) -> TestResult {
    let unit = seed_unit(&pool).await?;
    let (app, _, _) = make_app(pool.clone(), PERMISSIONS);
    let loan = json!({
        "expectedReturnDate": "2099-12-20", "purpose": "Rapat", "unitIds": [unit]
    });
    let (status, borrowed) = send(&app, Method::POST, "/inventory/loans", &loan).await?;
    assert_eq!(status, StatusCode::CREATED, "{borrowed}");
    let broken: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_conditions WHERE code = 'MAJOR_DAMAGE'")
            .fetch_one(&pool)
            .await?;
    let id = borrowed["data"]["id"].as_str().ok_or("no loan id")?;
    let uri = format!("/inventory/loans/{id}/return");
    let returned = json!({ "items": [{ "unitId": unit, "returnedConditionId": broken }] });
    let (status, body) = send(&app, Method::POST, &uri, &returned).await?;
    assert_eq!(status, StatusCode::OK, "{body}");

    let uri = "/inventory/asset-units?lendable=true";
    let (_, lendable) = send(&app, Method::GET, uri, &Value::Null).await?;
    assert_eq!(lendable["meta"]["total"], 0);
    assert_eq!(lendable["data"], json!([]));
    assert_eq!(available_units(&app).await?, 0);

    let (status, refused) = send(&app, Method::POST, "/inventory/loans", &loan).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refused["code"], "UNIT_NOT_LENDABLE");
    Ok(())
}
