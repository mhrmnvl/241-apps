use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use employee_service::app::build_router;
use employee_service::clients::academic_lookup::HttpAcademicLookup;
use employee_service::clients::account_provisioning::HttpAccountProvisioning;
use employee_service::clients::presence_lookup::HttpPresenceLookup;
use employee_service::state::EmployeeState;
use jiff_sqlx::ToSqlx;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::password::PasswordHasher;
use platform_core::profiles::{FullProfile, ProfileBatchClient};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = EmployeeState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-123".to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            ServiceClient::new(http, "prov-123".to_owned(), Duration::from_secs(3)),
            mock_uri,
        )),
        profile_lookup: Arc::new(ProfileBatchClient::<FullProfile>::with_max_entries(
            client.clone(),
            mock_uri.to_owned(),
            Duration::from_secs(60),
            2000,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri)),
        presence_lookup: Arc::new(HttpPresenceLookup::new(client, mock_uri)),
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
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn mount_identity(server: &MockServer, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": Uuid::new_v4().to_string(),
                "username": "employee-tester@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

fn data_strings(body: &Value, field: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let arr = body["data"].as_array().ok_or("expected data array")?;
    arr.iter()
        .map(|item| {
            item[field]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("missing string field {field}").into())
        })
        .collect()
}

fn resource_routes(base: &str, create_body: Value) -> Vec<(Method, String, Option<Value>)> {
    let id = Uuid::new_v4();
    let item = format!("{base}/{id}");
    vec![
        (Method::GET, base.to_owned(), None),
        (Method::GET, item.clone(), None),
        (Method::POST, base.to_owned(), Some(create_body)),
        (Method::PATCH, item.clone(), Some(json!({ "name": "Upd" }))),
        (Method::DELETE, item, None),
    ]
}

fn all_reference_routes() -> Vec<(Method, String, Option<Value>)> {
    let mut routes = Vec::with_capacity(15);
    routes.extend(resource_routes(
        "/employment-types",
        json!({ "code": "AUTH_ET", "name": "Auth ET" }),
    ));
    routes.extend(resource_routes(
        "/position-categories",
        json!({ "code": "AUTH_PC", "name": "Auth PC" }),
    ));
    routes.extend(resource_routes(
        "/positions",
        json!({ "name": "Auth Pos", "categoryId": Uuid::new_v4() }),
    ));
    routes
}

#[sqlx::test(migrations = "./migrations")]
async fn health_endpoint_is_public_and_propagates_request_id(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    let req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .body(Body::empty())?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn all_15_routes_require_bearer_and_exact_permissions(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &[]).await;
    let app = make_app(pool, &mock.uri())?;

    let routes = all_reference_routes();
    assert_eq!(routes.len(), 15);
    for (m, uri, payload) in routes {
        let (s401, _) = send_json(&app, m.clone(), &uri, None, payload.clone()).await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED, "expected 401 on {m} {uri}");
        let (s403, _) = send_json(&app, m.clone(), &uri, Some("tok"), payload).await?;
        assert_eq!(s403, StatusCode::FORBIDDEN, "expected 403 on {m} {uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_module_permissions_are_not_interchangeable(pool: PgPool) -> TestResult {
    let mock_pos = MockServer::start().await;
    mount_identity(&mock_pos, &["positions.read"]).await;
    let app_pos = make_app(pool.clone(), &mock_pos.uri())?;
    let (s_et, _) = send_json(&app_pos, Method::GET, "/employment-types", Some("t"), None).await?;
    assert_eq!(s_et, StatusCode::FORBIDDEN);

    let mock_et = MockServer::start().await;
    mount_identity(&mock_et, &["employment-types.read"]).await;
    let app_et = make_app(pool, &mock_et.uri())?;
    let (s_pc, _) = send_json(
        &app_et,
        Method::GET,
        "/position-categories",
        Some("t"),
        None,
    )
    .await?;
    let (s_p, _) = send_json(&app_et, Method::GET, "/positions", Some("t"), None).await?;
    assert_eq!(s_pc, StatusCode::FORBIDDEN);
    assert_eq!(s_p, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employment_types_list_pagination_search_and_get(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employment-types.read"]).await;
    let app = make_app(pool, &mock.uri())?;

    let (st, body) = send_json(&app, Method::GET, "/employment-types", Some("t"), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["meta"], json!({ "total": 6, "page": 1, "limit": 10 }));
    assert_eq!(
        data_strings(&body, "code")?,
        vec!["GTT", "GTY", "PNS", "PPPK", "PTT", "PTY"]
    );

    let (st_p2, body_p2) = send_json(
        &app,
        Method::GET,
        "/employment-types?page=2&limit=2",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_p2, StatusCode::OK);
    assert_eq!(
        body_p2["meta"],
        json!({ "total": 6, "page": 2, "limit": 2 })
    );
    assert_eq!(data_strings(&body_p2, "code")?, vec!["PNS", "PPPK"]);

    let (st_s, body_s) = send_json(
        &app,
        Method::GET,
        "/employment-types?search=guru",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_s, StatusCode::OK);
    assert_eq!(data_strings(&body_s, "code")?, vec!["GTT", "GTY"]);

    let first_id = body["data"][0]["id"].as_str().ok_or("missing id")?;
    let (st_get, body_get) = send_json(
        &app,
        Method::GET,
        &format!("/employment-types/{first_id}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(body_get["data"]["code"], "GTT");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employment_types_create_validation_and_update_name_only(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "employment-types.read",
            "employment-types.create",
            "employment-types.update",
        ],
    )
    .await;
    let app = make_app(pool, &mock.uri())?;

    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        "/employment-types",
        Some("t"),
        Some(json!({ "code": "pns", "name": "Duplikat PNS" })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_bad, _) = send_json(
        &app,
        Method::POST,
        "/employment-types",
        Some("t"),
        Some(json!({ "code": "   ", "name": "Valid" })),
    )
    .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);

    let (st_c, created) = send_json(
        &app,
        Method::POST,
        "/employment-types",
        Some("t"),
        Some(json!({ "code": "KONTRAK", "name": "Tenaga Kontrak" })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().ok_or("missing id")?;

    let (st_u, updated) = send_json(
        &app,
        Method::PATCH,
        &format!("/employment-types/{id}"),
        Some("t"),
        Some(json!({ "code": "IGNORED", "name": "Tenaga Kontrak Khusus" })),
    )
    .await?;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(updated["data"]["code"], "KONTRAK");
    assert_eq!(updated["data"]["name"], "Tenaga Kontrak Khusus");

    let (st_404, _) = send_json(
        &app,
        Method::GET,
        &format!("/employment-types/{}", Uuid::new_v4()),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employment_types_delete_in_use_guard_and_recreate(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "employment-types.read",
            "employment-types.create",
            "employment-types.delete",
        ],
    )
    .await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st_c, created) = send_json(
        &app,
        Method::POST,
        "/employment-types",
        Some("t"),
        Some(json!({ "code": "HONORER", "name": "Honorer" })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().ok_or("missing id")?;

    let emp_id: Uuid = sqlx::query_scalar(
        "INSERT INTO employees (user_id, employment_type_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(Uuid::parse_str(id)?)
    .fetch_one(&pool)
    .await?;

    let del_uri = format!("/employment-types/{id}");
    let (st_409, _) = send_json(&app, Method::DELETE, &del_uri, Some("t"), None).await?;
    assert_eq!(st_409, StatusCode::CONFLICT);

    sqlx::query("UPDATE employees SET deleted_at = now() WHERE id = $1")
        .bind(emp_id)
        .execute(&pool)
        .await?;

    let (st_204, _) = send_json(&app, Method::DELETE, &del_uri, Some("t"), None).await?;
    assert_eq!(st_204, StatusCode::NO_CONTENT);
    let (st_404, _) = send_json(&app, Method::GET, &del_uri, Some("t"), None).await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    let (st_404_del, _) = send_json(&app, Method::DELETE, &del_uri, Some("t"), None).await?;
    assert_eq!(st_404_del, StatusCode::NOT_FOUND);

    let (st_recreate, _) = send_json(
        &app,
        Method::POST,
        "/employment-types",
        Some("t"),
        Some(json!({ "code": "honorer", "name": "Honorer Baru" })),
    )
    .await?;
    assert_eq!(st_recreate, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn position_categories_list_duplicate_and_in_use_guard(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &["positions.read", "positions.create", "positions.delete"],
    )
    .await;
    let app = make_app(pool, &mock.uri())?;

    let (st, list) = send_json(&app, Method::GET, "/position-categories", Some("t"), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["meta"], json!({ "total": 3, "page": 1, "limit": 10 }));
    assert_eq!(
        data_strings(&list, "code")?,
        vec!["EDUCATION_STAFF", "EDUCATOR", "LEADERSHIP"]
    );

    let (st_esc, esc) = send_json(
        &app,
        Method::GET,
        "/position-categories?search=EDUCATION_STAFF",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_esc, StatusCode::OK);
    assert_eq!(data_strings(&esc, "code")?, vec!["EDUCATION_STAFF"]);

    let leadership_id = list["data"][2]["id"].as_str().ok_or("missing cat id")?;
    let (st_in_use, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/position-categories/{leadership_id}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_in_use, StatusCode::CONFLICT);

    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        "/position-categories",
        Some("t"),
        Some(json!({ "code": "leadership", "name": "Duplikat" })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn position_categories_create_update_delete_and_recreate(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "positions.read",
            "positions.create",
            "positions.update",
            "positions.delete",
        ],
    )
    .await;
    let app = make_app(pool, &mock.uri())?;

    let (st_c, created) = send_json(
        &app,
        Method::POST,
        "/position-categories",
        Some("t"),
        Some(json!({ "code": "SUPPORT", "name": "Pendukung" })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().ok_or("missing id")?;
    let uri = format!("/position-categories/{id}");

    let (st_u, updated) = send_json(
        &app,
        Method::PATCH,
        &uri,
        Some("t"),
        Some(json!({ "code": "NEW_CODE", "name": "Tim Pendukung" })),
    )
    .await?;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(updated["data"]["code"], "SUPPORT");
    assert_eq!(updated["data"]["name"], "Tim Pendukung");

    let (st_get, fetched) = send_json(&app, Method::GET, &uri, Some("t"), None).await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(fetched["data"]["id"], id);
    assert_eq!(fetched["data"]["code"], "SUPPORT");
    assert_eq!(fetched["data"]["name"], "Tim Pendukung");

    let (st_del, _) = send_json(&app, Method::DELETE, &uri, Some("t"), None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_404, _) = send_json(&app, Method::GET, &uri, Some("t"), None).await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    let (st_re, _) = send_json(
        &app,
        Method::POST,
        "/position-categories",
        Some("t"),
        Some(json!({ "code": "support", "name": "Tim Pendukung 2" })),
    )
    .await?;
    assert_eq!(st_re, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn positions_list_filters_pagination_and_nested_category(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["positions.read", "positions.create"]).await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st, list) = send_json(&app, Method::GET, "/positions", Some("t"), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["meta"], json!({ "total": 15, "page": 1, "limit": 10 }));
    assert_eq!(list["data"].as_array().map(Vec::len), Some(10));
    assert!(list["data"][0]["category"]["code"].is_string());

    let (st_clamp, clamped) = send_json(
        &app,
        Method::GET,
        "/positions?page=1&limit=100",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_clamp, StatusCode::OK);
    assert_eq!(
        clamped["meta"],
        json!({ "total": 15, "page": 1, "limit": 100 })
    );

    let leadership_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM position_categories WHERE code = 'LEADERSHIP' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;

    let (st_cat, by_cat) = send_json(
        &app,
        Method::GET,
        &format!("/positions?categoryId={leadership_id}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_cat, StatusCode::OK);
    assert_eq!(
        data_strings(&by_cat, "name")?,
        vec!["Kepala Madrasah", "Wakamad Kesantrian", "Wakamad Kurikulum"]
    );

    let (st_s, searched) = send_json(
        &app,
        Method::GET,
        "/positions?search=wakamad",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_s, StatusCode::OK);
    assert_eq!(
        data_strings(&searched, "name")?,
        vec!["Wakamad Kesantrian", "Wakamad Kurikulum"]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn positions_create_update_and_is_active_filter(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &["positions.read", "positions.create", "positions.update"],
    )
    .await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st_404, _) = send_json(
        &app,
        Method::POST,
        "/positions",
        Some("t"),
        Some(json!({ "name": "Orphan", "categoryId": Uuid::new_v4() })),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    let educator_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM position_categories WHERE code = 'EDUCATOR' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;
    let staff_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM position_categories WHERE code = 'EDUCATION_STAFF' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;

    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        "/positions",
        Some("t"),
        Some(json!({ "name": "guru", "categoryId": educator_id })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_c, created) = send_json(
        &app,
        Method::POST,
        "/positions",
        Some("t"),
        Some(json!({ "name": "Koordinator Lab", "categoryId": educator_id })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    assert_eq!(created["data"]["isActive"], true);
    assert_eq!(created["data"]["category"]["code"], "EDUCATOR");
    let pos_id = created["data"]["id"].as_str().ok_or("missing pos id")?;

    let (st_u_dup, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/positions/{pos_id}"),
        Some("t"),
        Some(json!({ "name": "GURU" })),
    )
    .await?;
    assert_eq!(st_u_dup, StatusCode::CONFLICT);

    let (st_u, updated) = send_json(
        &app,
        Method::PATCH,
        &format!("/positions/{pos_id}"),
        Some("t"),
        Some(json!({
            "name": "koordinator lab",
            "categoryId": staff_id,
            "isActive": false
        })),
    )
    .await?;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(updated["data"]["name"], "koordinator lab");
    assert_eq!(updated["data"]["isActive"], false);
    assert_eq!(updated["data"]["category"]["code"], "EDUCATION_STAFF");

    let (st_f, inactive) = send_json(
        &app,
        Method::GET,
        "/positions?isActive=false",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_f, StatusCode::OK);
    assert_eq!(data_strings(&inactive, "name")?, vec!["koordinator lab"]);
    Ok(())
}

async fn insert_active_assignment(
    pool: &PgPool,
    position_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let emp_type_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM employment_types WHERE code = 'PNS' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    let emp_id: Uuid = sqlx::query_scalar(
        "INSERT INTO employees (user_id, employment_type_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(emp_type_id)
    .fetch_one(pool)
    .await?;
    let link_id: Uuid = sqlx::query_scalar(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary) \
         VALUES ($1, $2, $3, true) RETURNING id",
    )
    .bind(emp_id)
    .bind(position_id)
    .bind(jiff::civil::date(2025, 7, 1).to_sqlx())
    .fetch_one(pool)
    .await?;
    Ok(link_id)
}

#[sqlx::test(migrations = "./migrations")]
async fn positions_delete_in_use_guard_and_recreate(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &["positions.read", "positions.create", "positions.delete"],
    )
    .await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let educator_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM position_categories WHERE code = 'EDUCATOR' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;
    let (st_c, created) = send_json(
        &app,
        Method::POST,
        "/positions",
        Some("t"),
        Some(json!({ "name": "Pembina OSIS", "categoryId": educator_id })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let pos_id = created["data"]["id"].as_str().ok_or("missing pos id")?;
    let uri = format!("/positions/{pos_id}");

    let (st_get, fetched) = send_json(&app, Method::GET, &uri, Some("t"), None).await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(fetched["data"]["id"], pos_id);
    assert_eq!(fetched["data"]["name"], "Pembina OSIS");
    assert_eq!(fetched["data"]["isActive"], true);
    assert_eq!(fetched["data"]["category"]["id"], educator_id.to_string());
    assert_eq!(fetched["data"]["category"]["code"], "EDUCATOR");
    assert_eq!(fetched["data"]["category"]["name"], "Pendidik");

    let link_id = insert_active_assignment(&pool, Uuid::parse_str(pos_id)?).await?;
    let (st_409, _) = send_json(&app, Method::DELETE, &uri, Some("t"), None).await?;
    assert_eq!(st_409, StatusCode::CONFLICT);

    sqlx::query("UPDATE employee_positions SET deleted_at = now() WHERE id = $1")
        .bind(link_id)
        .execute(&pool)
        .await?;

    let (st_204, _) = send_json(&app, Method::DELETE, &uri, Some("t"), None).await?;
    assert_eq!(st_204, StatusCode::NO_CONTENT);
    let (st_404, _) = send_json(&app, Method::GET, &uri, Some("t"), None).await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    let (st_re, _) = send_json(
        &app,
        Method::POST,
        "/positions",
        Some("t"),
        Some(json!({ "name": "pembina osis", "categoryId": educator_id })),
    )
    .await?;
    assert_eq!(st_re, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn positions_and_category_soft_delete_serialize_without_orphans(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "positions.read",
            "positions.create",
            "positions.update",
            "positions.delete",
        ],
    )
    .await;
    let app = make_app(pool.clone(), &mock.uri())?;

    for idx in 0..8 {
        let code = format!("RACE_CAT_{idx}");
        let (st_cat, cat) = send_json(
            &app,
            Method::POST,
            "/position-categories",
            Some("t"),
            Some(json!({ "code": code, "name": format!("Race Cat {idx}") })),
        )
        .await?;
        assert_eq!(st_cat, StatusCode::CREATED);
        let cat_id = cat["data"]["id"].as_str().ok_or("missing cat id")?;
        let del_uri = format!("/position-categories/{cat_id}");
        let pos_body = json!({ "name": format!("Race Pos {idx}"), "categoryId": cat_id });

        let (create_res, del_res) = tokio::join!(
            send_json(&app, Method::POST, "/positions", Some("t"), Some(pos_body)),
            send_json(&app, Method::DELETE, &del_uri, Some("t"), None),
        );
        let (st_pos, _) = create_res?;
        let (st_del, _) = del_res?;
        assert!(
            (st_pos == StatusCode::CREATED && st_del == StatusCode::CONFLICT)
                || (st_pos == StatusCode::NOT_FOUND && st_del == StatusCode::NO_CONTENT),
            "unexpected race outcome: create={st_pos}, delete={st_del}"
        );
    }

    let orphans: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM positions p
         JOIN position_categories c ON c.id = p.category_id
         WHERE p.deleted_at IS NULL AND c.deleted_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(orphans, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn positions_patch_rejects_soft_deleted_category(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &["positions.create", "positions.update", "positions.delete"],
    )
    .await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st_cat, cat) = send_json(
        &app,
        Method::POST,
        "/position-categories",
        Some("t"),
        Some(json!({ "code": "DEL_TARGET", "name": "Del Target" })),
    )
    .await?;
    assert_eq!(st_cat, StatusCode::CREATED);
    let del_cat_id = cat["data"]["id"].as_str().ok_or("missing cat id")?;
    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/position-categories/{del_cat_id}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let teacher_id: Uuid =
        sqlx::query_scalar("SELECT id FROM positions WHERE name = 'Guru' AND deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    let (st_patch, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/positions/{teacher_id}"),
        Some("t"),
        Some(json!({ "categoryId": del_cat_id })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::NOT_FOUND);
    Ok(())
}
