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

const ALL_REF_PERMS: &[&str] = &[
    "inventory-reference-data.read",
    "inventory-reference-data.create",
    "inventory-reference-data.update",
    "inventory-reference-data.delete",
];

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
            username: "inv-tester@mts241".to_owned(),
            session_id: "sess-1".to_owned(),
            roles: vec![],
            permissions: self.permissions.clone(),
        }))
    }
}

#[derive(Default)]
struct FakeAuditLog {
    entries: Mutex<Vec<AuditLogEntry>>,
    fail: bool,
}

#[async_trait]
impl AuditLogClient for FakeAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        self.entries.lock().await.push(entry);
        Ok(())
    }
}

fn make_app(
    pool: PgPool,
    permissions: &[&str],
    fail_audit: bool,
) -> (Router, Arc<FakeAuditLog>, Uuid) {
    let user_id = Uuid::new_v4();
    let audit = Arc::new(FakeAuditLog {
        entries: Mutex::new(Vec::new()),
        fail: fail_audit,
    });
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

fn assert_sorted_by_name_id(items: &[Value]) -> TestResult {
    for pair in items.windows(2) {
        let a_name = pair[0]["name"].as_str().ok_or("missing name")?;
        let b_name = pair[1]["name"].as_str().ok_or("missing name")?;
        let a_id = pair[0]["id"].as_str().ok_or("missing id")?;
        let b_id = pair[1]["id"].as_str().ok_or("missing id")?;
        assert!(
            (a_name, a_id) <= (b_name, b_id),
            "expected ({a_name}, {a_id}) <= ({b_name}, {b_id})"
        );
    }
    Ok(())
}

fn parse_uuid_field(val: &Value, field: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = val[field]
        .as_str()
        .ok_or_else(|| format!("missing string {field}"))?;
    Ok(Uuid::parse_str(raw)?)
}

#[sqlx::test(migrations = "./migrations")]
async fn metadata_returns_all_five_sorted_collections(pool: PgPool) -> TestResult {
    let (app, _audit, _) = make_app(pool.clone(), ALL_REF_PERMS, false);

    let (unauth_st, _) = send_json(&app, Method::GET, "/inventory/metadata", None, None).await?;
    assert_eq!(unauth_st, StatusCode::UNAUTHORIZED);

    for (code, name) in [("LOC-Z", "Zebra Ruang"), ("LOC-A", "Alpha Ruang")] {
        let (st, _) = send_json(
            &app,
            Method::POST,
            "/inventory/locations",
            Some("valid-token"),
            Some(json!({ "code": code, "name": name })),
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
    }

    let (st, body) = send_json(
        &app,
        Method::GET,
        "/inventory/metadata",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(
        data["categories"].as_array().map(Vec::len),
        Some(7),
        "expected 7 seeded categories"
    );
    assert_eq!(data["locations"].as_array().map(Vec::len), Some(2));
    assert_eq!(data["conditions"].as_array().map(Vec::len), Some(3));
    assert_eq!(data["statuses"].as_array().map(Vec::len), Some(6));
    assert_eq!(data["fundingSources"].as_array().map(Vec::len), Some(5));

    for key in [
        "categories",
        "locations",
        "conditions",
        "statuses",
        "fundingSources",
    ] {
        let arr = data[key].as_array().ok_or("expected array")?;
        assert_sorted_by_name_id(arr)?;
    }

    let (read_only_app, _, _) = make_app(pool, &["inventory-reference-data.read"], false);
    let (forbid_st, _) = send_json(
        &read_only_app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({ "code": "NOPE", "name": "Nope" })),
    )
    .await?;
    assert_eq!(forbid_st, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn category_crud_handles_parent_self_parent_depreciation_and_duplicate_code(
    pool: PgPool,
) -> TestResult {
    let (app, audit, user_id) = make_app(pool, ALL_REF_PERMS, false);

    let (st_p, body_p) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({
            "code": "CAT_PARENT",
            "name": "Induk Aset",
            "depreciationRatePercent": 12.5
        })),
    )
    .await?;
    assert_eq!(st_p, StatusCode::CREATED);
    let parent_id = parse_uuid_field(&body_p["data"], "id")?;
    assert_eq!(body_p["data"]["depreciationRatePercent"], 12.5);
    assert_eq!(body_p["data"]["parentId"], Value::Null);

    let (st_c, body_c) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({
            "code": "CAT_CHILD",
            "name": "Anak Aset",
            "parentId": parent_id,
            "depreciationRatePercent": 12.5
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let child_id = parse_uuid_field(&body_c["data"], "id")?;
    assert_eq!(body_c["data"]["parentId"], parent_id.to_string());
    assert_eq!(body_c["data"]["depreciationRatePercent"], 12.5);

    let (st_bad_parent, body_bad_parent) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({
            "code": "CAT_BAD_P",
            "name": "Invalid Parent",
            "parentId": Uuid::new_v4(),
            "depreciationRatePercent": 5.0
        })),
    )
    .await?;
    assert_eq!(st_bad_parent, StatusCode::BAD_REQUEST);
    assert_eq!(body_bad_parent["code"], "PARENT_CATEGORY_NOT_FOUND");

    let (st_self, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/categories/{child_id}"),
        Some("valid-token"),
        Some(json!({ "parentId": child_id })),
    )
    .await?;
    assert_eq!(st_self, StatusCode::BAD_REQUEST);

    let (st_clear, body_clear) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/categories/{child_id}"),
        Some("valid-token"),
        Some(json!({ "name": "Anak Baru", "parentId": null })),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert_eq!(body_clear["data"]["name"], "Anak Baru");
    assert_eq!(body_clear["data"]["parentId"], Value::Null);
    assert_eq!(body_clear["data"]["depreciationRatePercent"], 12.5);

    let (st_dup, body_dup) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({
            "code": "CAT_PARENT",
            "name": "Duplikat",
            "depreciationRatePercent": 0.0
        })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    assert_eq!(body_dup["code"], "DUPLICATE_RECORD");

    let (st_search, body_search) = send_json(
        &app,
        Method::GET,
        "/inventory/categories?search=anak",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_search, StatusCode::OK);
    let hits = body_search["data"].as_array().ok_or("expected array")?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0]["code"], "CAT_CHILD");

    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/categories/{child_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_del_404, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/categories/{child_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_404, StatusCode::NOT_FOUND);

    let entries = audit.entries.lock().await;
    let actions: Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
    assert!(actions.contains(&"inventory-reference-data.create-category"));
    assert!(actions.contains(&"inventory-reference-data.update-category"));
    assert!(actions.contains(&"inventory-reference-data.delete-category"));
    let actor = Some(user_id.to_string());
    assert!(entries.iter().all(|entry| entry.user_id == actor));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn location_condition_funding_source_crud_preserves_omitted_and_clears_null_patch_fields(
    pool: PgPool,
) -> TestResult {
    let (app, audit, _) = make_app(pool, ALL_REF_PERMS, false);

    let (st_loc, body_loc) = send_json(
        &app,
        Method::POST,
        "/inventory/locations",
        Some("valid-token"),
        Some(json!({
            "code": "LOC-1",
            "name": "Lab IPA",
            "building": "Gedung A",
            "room": "R-101",
            "rack": "Rak 1",
            "description": "Catatan awal"
        })),
    )
    .await?;
    assert_eq!(st_loc, StatusCode::CREATED);
    let loc_id = parse_uuid_field(&body_loc["data"], "id")?;

    for query in ["r-101", "gedung%20a", "loc-1", "lab"] {
        let (st, res) = send_json(
            &app,
            Method::GET,
            &format!("/inventory/locations?search={query}"),
            Some("valid-token"),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(res["data"].as_array().map(Vec::len), Some(1));
    }

    let (st_loc_patch, body_loc_patch) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/locations/{loc_id}"),
        Some("valid-token"),
        Some(json!({ "building": null, "room": "R-102" })),
    )
    .await?;
    assert_eq!(st_loc_patch, StatusCode::OK);
    assert_eq!(body_loc_patch["data"]["building"], Value::Null);
    assert_eq!(body_loc_patch["data"]["room"], "R-102");
    assert_eq!(body_loc_patch["data"]["rack"], "Rak 1");
    assert_eq!(body_loc_patch["data"]["description"], "Catatan awal");

    let (st_loc_dup, _) = send_json(
        &app,
        Method::POST,
        "/inventory/locations",
        Some("valid-token"),
        Some(json!({ "code": "LOC-1", "name": "Lain" })),
    )
    .await?;
    assert_eq!(st_loc_dup, StatusCode::CONFLICT);

    let (st_cond, body_cond) = send_json(
        &app,
        Method::POST,
        "/inventory/conditions",
        Some("valid-token"),
        Some(json!({ "code": "FAIR", "name": "Cukup" })),
    )
    .await?;
    assert_eq!(st_cond, StatusCode::CREATED);
    assert_eq!(body_cond["data"]["isUsable"], true);
    let cond_id = parse_uuid_field(&body_cond["data"], "id")?;

    let (st_cond_patch, body_cond_patch) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/conditions/{cond_id}"),
        Some("valid-token"),
        Some(json!({ "isUsable": false })),
    )
    .await?;
    assert_eq!(st_cond_patch, StatusCode::OK);
    assert_eq!(body_cond_patch["data"]["isUsable"], false);
    assert_eq!(body_cond_patch["data"]["name"], "Cukup");

    let (st_cond_search, body_cond_search) = send_json(
        &app,
        Method::GET,
        "/inventory/conditions?search=cukup",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_cond_search, StatusCode::OK);
    assert_eq!(body_cond_search["data"].as_array().map(Vec::len), Some(1));

    let (st_fs, body_fs) = send_json(
        &app,
        Method::POST,
        "/inventory/funding-sources",
        Some("valid-token"),
        Some(json!({
            "code": "ALUMNI",
            "name": "Donasi Alumni",
            "description": "Dana tahunan"
        })),
    )
    .await?;
    assert_eq!(st_fs, StatusCode::CREATED);
    let fs_id = parse_uuid_field(&body_fs["data"], "id")?;

    let (st_fs_clear, body_fs_clear) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/funding-sources/{fs_id}"),
        Some("valid-token"),
        Some(json!({ "description": null })),
    )
    .await?;
    assert_eq!(st_fs_clear, StatusCode::OK);
    assert_eq!(body_fs_clear["data"]["description"], Value::Null);
    assert_eq!(body_fs_clear["data"]["name"], "Donasi Alumni");

    let (st_fs_set, body_fs_set) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/funding-sources/{fs_id}"),
        Some("valid-token"),
        Some(json!({ "description": "Dana diperbarui" })),
    )
    .await?;
    assert_eq!(st_fs_set, StatusCode::OK);
    assert_eq!(body_fs_set["data"]["description"], "Dana diperbarui");

    let (st_fs_search, body_fs_search) = send_json(
        &app,
        Method::GET,
        "/inventory/funding-sources?search=alumni",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_fs_search, StatusCode::OK);
    assert_eq!(body_fs_search["data"].as_array().map(Vec::len), Some(1));

    for uri in [
        format!("/inventory/locations/{loc_id}"),
        format!("/inventory/conditions/{cond_id}"),
        format!("/inventory/funding-sources/{fs_id}"),
    ] {
        let (st_del, _) = send_json(&app, Method::DELETE, &uri, Some("valid-token"), None).await?;
        assert_eq!(st_del, StatusCode::NO_CONTENT);
    }

    let entries = audit.entries.lock().await;
    let actions: Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
    for expected in [
        "inventory-reference-data.create-location",
        "inventory-reference-data.update-location",
        "inventory-reference-data.delete-location",
        "inventory-reference-data.create-condition",
        "inventory-reference-data.update-condition",
        "inventory-reference-data.delete-condition",
        "inventory-reference-data.create-funding-source",
        "inventory-reference-data.update-funding-source",
        "inventory-reference-data.delete-funding-source",
    ] {
        assert!(
            actions.contains(&expected),
            "missing audit action {expected}"
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn status_delete_blocks_system_key_and_allows_custom_status_delete(
    pool: PgPool,
) -> TestResult {
    let (app, audit, _) = make_app(pool, ALL_REF_PERMS, false);

    let (st_prot, body_prot) = send_json(
        &app,
        Method::DELETE,
        "/inventory/statuses/10000000-0000-0000-0000-000000000001",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_prot, StatusCode::BAD_REQUEST);
    assert_eq!(body_prot["code"], "SYSTEM_STATUS_NOT_DELETABLE");

    let (st_dup_sys, body_dup_sys) = send_json(
        &app,
        Method::POST,
        "/inventory/statuses",
        Some("valid-token"),
        Some(json!({
            "code": "DUP_SYS",
            "name": "Duplicate System Key",
            "systemKey": "AVAILABLE"
        })),
    )
    .await?;
    assert_eq!(st_dup_sys, StatusCode::CONFLICT);
    assert_eq!(body_dup_sys["code"], "DUPLICATE_RECORD");

    let (st_custom, body_custom) = send_json(
        &app,
        Method::POST,
        "/inventory/statuses",
        Some("valid-token"),
        Some(json!({
            "code": "MAINTENANCE",
            "name": "Dalam Perawatan",
            "allowTransactions": false
        })),
    )
    .await?;
    assert_eq!(st_custom, StatusCode::CREATED);
    assert_eq!(body_custom["data"]["systemKey"], Value::Null);
    assert_eq!(body_custom["data"]["allowTransactions"], false);
    let custom_id = parse_uuid_field(&body_custom["data"], "id")?;

    let (st_patch, body_patch) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/statuses/{custom_id}"),
        Some("valid-token"),
        Some(json!({ "name": "Perawatan Rutin" })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);
    assert_eq!(body_patch["data"]["name"], "Perawatan Rutin");
    assert_eq!(body_patch["data"]["allowTransactions"], false);

    let (st_patch_dup_sys, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/statuses/{custom_id}"),
        Some("valid-token"),
        Some(json!({ "systemKey": "AVAILABLE" })),
    )
    .await?;
    assert_eq!(st_patch_dup_sys, StatusCode::CONFLICT);

    let (st_search, body_search) = send_json(
        &app,
        Method::GET,
        "/inventory/statuses?search=perawatan",
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(body_search["data"].as_array().map(Vec::len), Some(1));

    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/statuses/{custom_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let entries = audit.entries.lock().await;
    let actions: Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
    assert!(actions.contains(&"inventory-reference-data.create-status"));
    assert!(actions.contains(&"inventory-reference-data.update-status"));
    assert!(actions.contains(&"inventory-reference-data.delete-status"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_referenced_category_returns_409_resource_in_use(pool: PgPool) -> TestResult {
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_categories WHERE code = 'ELECTRONICS'")
            .fetch_one(&pool)
            .await?;
    sqlx::query(
        "INSERT INTO inventory_assets (asset_number, name, category_id, purchase_date, purchase_price) \
         VALUES ('AST-REF-001', 'Laptop Lab', $1, '2026-01-10', 8000000)",
    )
    .bind(category_id)
    .execute(&pool)
    .await?;

    let (app, _, _) = make_app(pool, ALL_REF_PERMS, true);
    let (st, body) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/categories/{category_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(body["code"], "RESOURCE_IN_USE");

    let (st_create, _) = send_json(
        &app,
        Method::POST,
        "/inventory/conditions",
        Some("valid-token"),
        Some(json!({ "code": "AUDIT_DOWN_OK", "name": "Audit Outage Survives" })),
    )
    .await?;
    assert_eq!(st_create, StatusCode::CREATED);
    Ok(())
}

#[test]
fn reference_data_openapi_registers_all_21_paths_and_schemas() -> TestResult {
    let doc = build_openapi_document();
    let json = serde_json::to_value(doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    assert!(
        paths
            .get("/inventory/metadata")
            .is_some_and(|p| p.get("get").is_some())
    );
    for base in [
        "/inventory/categories",
        "/inventory/locations",
        "/inventory/conditions",
        "/inventory/statuses",
        "/inventory/funding-sources",
    ] {
        let col = paths.get(base).ok_or_else(|| format!("missing {base}"))?;
        assert!(col.get("get").is_some(), "missing GET {base}");
        assert!(col.get("post").is_some(), "missing POST {base}");
        let item_path = format!("{base}/{{id}}");
        let item = paths
            .get(&item_path)
            .ok_or_else(|| format!("missing {item_path}"))?;
        assert!(item.get("patch").is_some(), "missing PATCH {item_path}");
        assert!(item.get("delete").is_some(), "missing DELETE {item_path}");
    }
    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    for schema in [
        "InventoryStatusKey",
        "InventoryCategoryDto",
        "CreateCategoryInput",
        "UpdateCategoryInput",
        "InventoryLocationDto",
        "CreateLocationInput",
        "UpdateLocationInput",
        "InventoryConditionDto",
        "CreateConditionInput",
        "UpdateConditionInput",
        "InventoryStatusDto",
        "CreateStatusInput",
        "UpdateStatusInput",
        "InventoryFundingSourceDto",
        "CreateFundingSourceInput",
        "UpdateFundingSourceInput",
        "InventoryMetadataDto",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reference_data_router_enforces_body_limit_and_validation_bounds(
    pool: PgPool,
) -> TestResult {
    let (app, _, _) = make_app(pool, ALL_REF_PERMS, false);

    let oversized = vec![b'a'; DEFAULT_BODY_LIMIT_BYTES + 1];
    let limit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/inventory/categories")
                .header("authorization", "Bearer valid-token")
                .header("content-type", "application/json")
                .header("content-length", oversized.len())
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(limit_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    for payload in [
        json!({ "code": "  ", "name": "Valid" }),
        json!({ "code": "a".repeat(51), "name": "Valid" }),
        json!({ "code": "OK", "name": "Valid", "depreciationRatePercent": 10.125 }),
    ] {
        let (st, _) = send_json(
            &app,
            Method::POST,
            "/inventory/categories",
            Some("valid-token"),
            Some(payload),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (st_rack, _) = send_json(
        &app,
        Method::POST,
        "/inventory/locations",
        Some("valid-token"),
        Some(json!({ "code": "LOC-BAD", "name": "Valid", "rack": "r".repeat(51) })),
    )
    .await?;
    assert_eq!(st_rack, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn status_patch_protects_system_key_and_loan_status_allow_transactions(
    pool: PgPool,
) -> TestResult {
    let (app, _, _) = make_app(pool, ALL_REF_PERMS, false);
    let loan_pending = "/inventory/statuses/10000000-0000-0000-0000-000000000002";
    let loan_approved = "/inventory/statuses/10000000-0000-0000-0000-000000000003";
    let loaned = "/inventory/statuses/10000000-0000-0000-0000-000000000004";

    let (st_clear, body_clear) = send_json(
        &app,
        Method::PATCH,
        loan_pending,
        Some("valid-token"),
        Some(json!({ "systemKey": null })),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::BAD_REQUEST);
    assert_eq!(body_clear["code"], "SYSTEM_STATUS_LOCKED");

    let (st_swap, body_swap) = send_json(
        &app,
        Method::PATCH,
        loan_approved,
        Some("valid-token"),
        Some(json!({ "systemKey": "LOAN_RETURNED" })),
    )
    .await?;
    assert_eq!(st_swap, StatusCode::BAD_REQUEST);
    assert_eq!(body_swap["code"], "SYSTEM_STATUS_LOCKED");

    let (st_tx, body_tx) = send_json(
        &app,
        Method::PATCH,
        loaned,
        Some("valid-token"),
        Some(json!({ "allowTransactions": true })),
    )
    .await?;
    assert_eq!(st_tx, StatusCode::BAD_REQUEST);
    assert_eq!(body_tx["code"], "LOAN_STATUS_NOT_LENDABLE");

    let (st_rename, body_rename) = send_json(
        &app,
        Method::PATCH,
        loaned,
        Some("valid-token"),
        Some(json!({ "name": "Dipinjam" })),
    )
    .await?;
    assert_eq!(st_rename, StatusCode::OK);
    assert_eq!(body_rename["data"]["name"], "Dipinjam");
    assert_eq!(body_rename["data"]["systemKey"], "LOANED");
    assert_eq!(body_rename["data"]["allowTransactions"], false);

    let (st_same_key, body_same_key) = send_json(
        &app,
        Method::PATCH,
        loaned,
        Some("valid-token"),
        Some(json!({
            "name": "Sedang Dipinjam",
            "systemKey": "LOANED",
            "allowTransactions": false
        })),
    )
    .await?;
    assert_eq!(st_same_key, StatusCode::OK);
    assert_eq!(body_same_key["data"]["name"], "Sedang Dipinjam");
    assert_eq!(body_same_key["data"]["systemKey"], "LOANED");

    let (st_missing, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/statuses/{}", Uuid::new_v4()),
        Some("valid-token"),
        Some(json!({ "name": "Tidak Ada" })),
    )
    .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_referenced_funding_source_returns_409_resource_in_use(pool: PgPool) -> TestResult {
    let (app, _, _) = make_app(pool.clone(), ALL_REF_PERMS, false);
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM inventory_categories WHERE code = 'ELECTRONICS'")
            .fetch_one(&pool)
            .await?;

    let (st_used, body_used) = send_json(
        &app,
        Method::POST,
        "/inventory/funding-sources",
        Some("valid-token"),
        Some(json!({ "code": "FS_USED", "name": "Dana Terpakai" })),
    )
    .await?;
    assert_eq!(st_used, StatusCode::CREATED);
    let used_id = parse_uuid_field(&body_used["data"], "id")?;

    let (st_free, body_free) = send_json(
        &app,
        Method::POST,
        "/inventory/funding-sources",
        Some("valid-token"),
        Some(json!({ "code": "FS_FREE", "name": "Dana Bebas" })),
    )
    .await?;
    assert_eq!(st_free, StatusCode::CREATED);
    let free_id = parse_uuid_field(&body_free["data"], "id")?;

    sqlx::query(
        "INSERT INTO inventory_assets (asset_number, name, category_id, funding_source_id, purchase_date, purchase_price) \
         VALUES ('AST-FS-001', 'Proyektor', $1, $2, '2026-01-15', 5000000)",
    )
    .bind(category_id)
    .bind(used_id)
    .execute(&pool)
    .await?;

    let (st_del_used, body_del_used) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/funding-sources/{used_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_used, StatusCode::CONFLICT);
    assert_eq!(body_del_used["code"], "RESOURCE_IN_USE");

    let (st_del_free, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/inventory/funding-sources/{free_id}"),
        Some("valid-token"),
        None,
    )
    .await?;
    assert_eq!(st_del_free, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn category_patch_rejects_indirect_cycles_and_checks_404_first(pool: PgPool) -> TestResult {
    let (app, _, _) = make_app(pool, ALL_REF_PERMS, false);

    let (st_a, body_a) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({ "code": "CYC_A", "name": "Cycle A" })),
    )
    .await?;
    assert_eq!(st_a, StatusCode::CREATED);
    let id_a = parse_uuid_field(&body_a["data"], "id")?;

    let (st_b, body_b) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({ "code": "CYC_B", "name": "Cycle B", "parentId": id_a })),
    )
    .await?;
    assert_eq!(st_b, StatusCode::CREATED);
    let id_b = parse_uuid_field(&body_b["data"], "id")?;

    let (st_c, body_c) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({ "code": "CYC_C", "name": "Cycle C", "parentId": id_b })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id_c = parse_uuid_field(&body_c["data"], "id")?;

    let (st_d, body_d) = send_json(
        &app,
        Method::POST,
        "/inventory/categories",
        Some("valid-token"),
        Some(json!({ "code": "CYC_D", "name": "Cycle D" })),
    )
    .await?;
    assert_eq!(st_d, StatusCode::CREATED);
    let id_d = parse_uuid_field(&body_d["data"], "id")?;

    let (st_ab, body_ab) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/categories/{id_a}"),
        Some("valid-token"),
        Some(json!({ "parentId": id_b })),
    )
    .await?;
    assert_eq!(st_ab, StatusCode::BAD_REQUEST);
    assert_eq!(body_ab["code"], "CATEGORY_CYCLE");

    let (st_ac, body_ac) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/categories/{id_a}"),
        Some("valid-token"),
        Some(json!({ "parentId": id_c })),
    )
    .await?;
    assert_eq!(st_ac, StatusCode::BAD_REQUEST);
    assert_eq!(body_ac["code"], "CATEGORY_CYCLE");

    let (st_valid, body_valid) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/categories/{id_c}"),
        Some("valid-token"),
        Some(json!({ "parentId": id_d })),
    )
    .await?;
    assert_eq!(st_valid, StatusCode::OK);
    assert_eq!(body_valid["data"]["parentId"], id_d.to_string());

    let missing_id = Uuid::new_v4();
    let (st_404, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/inventory/categories/{missing_id}"),
        Some("valid-token"),
        Some(json!({ "parentId": missing_id })),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}
