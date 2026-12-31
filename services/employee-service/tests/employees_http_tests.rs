use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use employee_service::app::build_router;
use employee_service::clients::academic_lookup::HttpAcademicLookup;
use employee_service::clients::account_provisioning::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountProvisioningPort,
    AccountRecord, HttpAccountProvisioning, ProvisionAccountInput, UpdateAccountProfileInput,
};
use employee_service::clients::presence_lookup::HttpPresenceLookup;
use employee_service::state::EmployeeState;
use jiff::civil::Date;
use serde_json::{Value, json};
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::error::AppError;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::password::PasswordHasher;
use service_kit::profiles::{FullProfile, ProfileBatchClient, ProfileLookup};
use service_kit::service_client::ServiceClient;
use service_kit::time::jakarta_tz;
use service_kit::time::today_jakarta;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "prov-123";

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let provisioning = Arc::new(HttpAccountProvisioning::new(
        ServiceClient::new(http, PROV_TOKEN.to_owned(), Duration::from_secs(3)),
        mock_uri,
    ));
    make_app_with_provisioning(pool, mock_uri, provisioning)
}

fn make_app_with_ports(
    pool: PgPool,
    mock_uri: &str,
    account_provisioning: Arc<dyn AccountProvisioningPort>,
    profile_lookup: Arc<dyn ProfileLookup<FullProfile>>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), PROV_TOKEN.to_owned(), Duration::from_secs(3));
    let state = EmployeeState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: PROV_TOKEN.to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            PROV_TOKEN.to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            mock_uri,
            PROV_TOKEN.to_owned(),
            Duration::from_secs(3),
        )),
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning,
        profile_lookup,
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri)),
        presence_lookup: Arc::new(HttpPresenceLookup::new(client, mock_uri)),
    };
    Ok(build_router(state))
}

fn make_app_with_provisioning(
    pool: PgPool,
    mock_uri: &str,
    account_provisioning: Arc<dyn AccountProvisioningPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, PROV_TOKEN.to_owned(), Duration::from_secs(3));
    let profile_lookup = Arc::new(ProfileBatchClient::<FullProfile>::with_max_entries(
        client,
        mock_uri.to_owned(),
        Duration::from_secs(60),
        2000,
    ));
    make_app_with_ports(pool, mock_uri, account_provisioning, profile_lookup)
}

async fn send_req(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    if let Some(tok) = prov {
        req = req.header("x-provisioning-token", tok);
    }
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_req(app, method, uri, bearer, None, body).await
}

async fn mount_identity_for(server: &MockServer, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "employee-tester@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_identity(server: &MockServer, perms: &[&str]) {
    mount_identity_for(server, Uuid::new_v4(), perms).await;
}

async fn seeded_et_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM employment_types WHERE code = $1 AND deleted_at IS NULL")
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn seeded_pos_id(pool: &PgPool, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM positions WHERE name = $1 AND deleted_at IS NULL")
        .bind(name)
        .fetch_one(pool)
        .await
}

async fn seeded_cat_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM position_categories WHERE code = $1 AND deleted_at IS NULL")
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn insert_employee_row(
    pool: &PgPool,
    user_id: Uuid,
    nip: Option<&str>,
    nuptk: Option<&str>,
    et_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO employees (user_id, nip, nuptk, employment_type_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(user_id)
    .bind(nip)
    .bind(nuptk)
    .bind(et_id)
    .fetch_one(pool)
    .await
}

async fn insert_emp_pos_row(
    pool: &PgPool,
    emp_id: Uuid,
    pos_id: Uuid,
    hire_date: Date,
    is_primary: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(emp_id)
    .bind(pos_id)
    .bind(jiff_sqlx::ToSqlx::to_sqlx(hire_date))
    .bind(is_primary)
    .fetch_one(pool)
    .await
}

fn profile_json(user_id: Uuid, name: &str, nik: &str, is_active: bool) -> Value {
    json!({
        "userId": user_id.to_string(),
        "username": nik,
        "isActive": is_active,
        "name": name,
        "nik": nik,
        "gender": "MALE",
        "birthPlace": "Bandung",
        "birthDate": "1985-04-10",
        "email": "emp@mts241.sch.id",
        "phone": "08123456789"
    })
}

struct FreshAccountResponder;

impl Respond for FreshAccountResponder {
    fn respond(&self, _request: &WireRequest) -> ResponseTemplate {
        ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": Uuid::new_v4().to_string() }
        }))
    }
}

struct SoftDeleteAfterProvision {
    inner: HttpAccountProvisioning,
    pool: PgPool,
    et_id: Uuid,
}

#[async_trait]
impl AccountProvisioningPort for SoftDeleteAfterProvision {
    async fn provision(&self, input: ProvisionAccountInput) -> Result<Uuid, AppError> {
        let user_id = self.inner.provision(input).await?;
        sqlx::query("UPDATE employment_types SET deleted_at = now() WHERE id = $1")
            .bind(self.et_id)
            .execute(&self.pool)
            .await?;
        Ok(user_id)
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        self.inner.deprovision(user_id).await
    }

    async fn take_back(&self, user_id: Uuid) -> Result<(), AppError> {
        self.inner.take_back(user_id).await
    }

    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError> {
        self.inner.set_active(user_id, is_active).await
    }

    async fn update_profile(
        &self,
        user_id: Uuid,
        input: UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError> {
        self.inner.update_profile(user_id, input).await
    }

    async fn lookup(
        &self,
        username: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError> {
        self.inner.lookup(username, nik).await
    }

    async fn lookup_many(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError> {
        self.inner.lookup_many(accounts).await
    }
}

struct CountingProfilesResponder {
    calls: Arc<AtomicUsize>,
    payload: Value,
}

impl Respond for CountingProfilesResponder {
    fn respond(&self, _request: &WireRequest) -> ResponseTemplate {
        self.calls.fetch_add(1, Ordering::SeqCst);
        ResponseTemplate::new(200).set_body_json(json!({ "data": self.payload }))
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_and_permissions_enforced_for_employee_and_position_routes(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &[]).await;
    let app = make_app(pool.clone(), &mock.uri())?;
    let id = Uuid::new_v4();
    let link_id = Uuid::new_v4();
    let routes = vec![
        (Method::GET, "/employees".to_owned(), None),
        (Method::GET, "/employees/me".to_owned(), None),
        (Method::GET, "/employees/summary".to_owned(), None),
        (Method::GET, format!("/employees/{id}"), None),
        (
            Method::POST,
            "/employees".to_owned(),
            Some(json!({
                "name": "Auth Emp",
                "nik": "3201011505800099",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1990-01-01",
                "employmentTypeId": id
            })),
        ),
        (Method::PATCH, format!("/employees/{id}"), Some(json!({}))),
        (Method::DELETE, format!("/employees/{id}"), None),
        (
            Method::PATCH,
            format!("/employees/{id}/profile"),
            Some(json!({})),
        ),
        (
            Method::PATCH,
            format!("/employees/{id}/toggle-active?isActive=false"),
            None,
        ),
        (
            Method::GET,
            format!("/employee-positions?employeeId={id}"),
            None,
        ),
        (
            Method::POST,
            format!("/employee-positions?employeeId={id}"),
            Some(json!({ "positionId": id, "hireDate": "2025-01-01" })),
        ),
        (
            Method::PATCH,
            format!("/employee-positions/{link_id}?employeeId={id}"),
            Some(json!({})),
        ),
        (
            Method::DELETE,
            format!("/employee-positions/{link_id}?employeeId={id}"),
            None,
        ),
    ];
    for (m, uri, payload) in routes {
        let (s401, _) = send_json(&app, m.clone(), &uri, None, payload.clone()).await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED, "expected 401 on {m} {uri}");
        let (s403, _) = send_json(&app, m.clone(), &uri, Some("tok"), payload).await?;
        assert_eq!(s403, StatusCode::FORBIDDEN, "expected 403 on {m} {uri}");
    }
    let read_mock = MockServer::start().await;
    mount_identity(&read_mock, &["employees.read"]).await;
    let read_app = make_app(pool, &read_mock.uri())?;
    let (s_me, _) = send_json(&read_app, Method::GET, "/employees/me", Some("tok"), None).await?;
    assert_eq!(s_me, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_employee_defaults_username_hashes_argon2id_and_assigns_primary(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.create", "employees.read-personal"]).await;
    let created_uid = Uuid::new_v4();
    let et_id = seeded_et_id(&pool, "PNS").await?;
    let teacher_id = seeded_pos_id(&pool, "Guru").await?;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": created_uid.to_string() }
        })))
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Budi Santoso",
            "nik": "3201011505800001",
            "gender": "MALE",
            "birthPlace": "Surabaya",
            "birthDate": "1980-06-15",
            "email": "budi@mts241.sch.id",
            "phone": "081234567890",
            "nip": "198006152005011001",
            "employmentTypeId": et_id,
            "positionId": teacher_id
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "body: {body}");
    assert_eq!(body["data"]["userId"], created_uid.to_string());
    assert_eq!(body["data"]["nip"], "198006152005011001");
    assert_eq!(body["data"]["employmentType"]["code"], "PNS");
    assert_eq!(body["data"]["user"]["username"], "198006152005011001");
    assert_eq!(body["data"]["user"]["profile"]["name"], "Budi Santoso");
    assert_eq!(body["data"]["personal"]["birthPlace"], "Surabaya");
    assert_eq!(body["data"]["personal"]["birthDate"], "1980-06-15");
    assert_eq!(body["data"]["personal"]["email"], "budi@mts241.sch.id");
    assert_eq!(body["data"]["personal"]["phone"], "081234567890");
    let positions = body["data"]["positions"].as_array().ok_or("positions")?;
    assert_eq!(positions.len(), 1);
    assert_eq!(positions[0]["isPrimary"], true);
    assert_eq!(positions[0]["position"]["name"], "Guru");
    assert_eq!(
        positions[0]["hireDate"],
        today_jakarta(&jakarta_tz())
            .strftime("%Y-%m-%d")
            .to_string()
    );

    let reqs = mock.received_requests().await.ok_or("reqs")?;
    let post_acc = reqs
        .iter()
        .find(|r| r.method == Method::POST && r.url.path() == "/accounts")
        .ok_or("missing POST /accounts")?;
    let sent: Value = serde_json::from_slice(&post_acc.body)?;
    assert_eq!(sent["username"], "198006152005011001");
    assert_eq!(sent["roleCode"], "EMPLOYEE");
    let hash = sent["passwordHash"].as_str().ok_or("passwordHash")?;
    assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert_eq!(sent["profile"]["birthDate"], "1980-06-15");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_employee_username_fallback_and_validation_errors(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.create"]).await;
    let et_id = seeded_et_id(&pool, "GTY").await?;
    let cat_id = seeded_cat_id(&pool, "EDUCATOR").await?;
    let inactive_pos: Uuid = sqlx::query_scalar(
        "INSERT INTO positions (name, category_id, is_active) VALUES ($1, $2, false) RETURNING id",
    )
    .bind("Jabatan Nonaktif")
    .bind(cat_id)
    .fetch_one(&pool)
    .await?;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(FreshAccountResponder)
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let (st_short, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "username": "ab",
            "name": "Pendek",
            "nik": "3201011505800002",
            "gender": "FEMALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_short, StatusCode::BAD_REQUEST);

    let (st_short_pw, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "password": "short77",
            "name": "Short Pw",
            "nik": "3201011505800008",
            "gender": "FEMALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_short_pw, StatusCode::BAD_REQUEST);

    let (st_ws_pw, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "password": "   ",
            "name": "Whitespace Pw",
            "nik": "3201011505800009",
            "gender": "FEMALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_ws_pw, StatusCode::BAD_REQUEST);

    let (st_inact, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Test Pos",
            "nik": "3201011505800003",
            "gender": "FEMALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id,
            "positionId": inactive_pos
        })),
    )
    .await?;
    assert_eq!(st_inact, StatusCode::BAD_REQUEST);

    let (st_nuptk, body_nuptk) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Siti Aminah",
            "nik": "3201011505800004",
            "nuptk": "9988776655443322",
            "gender": "FEMALE",
            "birthPlace": "Garut",
            "birthDate": "1992-05-20T00:00:00Z",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_nuptk, StatusCode::CREATED);
    assert_eq!(body_nuptk["data"]["user"]["username"], "9988776655443322");

    let (st_nik, body_nik) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "password": "  Pass1234  ",
            "name": "Dedi",
            "nik": "3201011505800005",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1993-05-20",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_nik, StatusCode::CREATED);
    assert_eq!(body_nik["data"]["user"]["username"], "3201011505800005");
    let reqs = mock.received_requests().await.ok_or("reqs")?;
    let last_post = reqs
        .iter()
        .rev()
        .find(|r| r.method == Method::POST && r.url.path() == "/accounts")
        .ok_or("missing POST /accounts")?;
    let sent: Value = serde_json::from_slice(&last_post.body)?;
    let hash_str = sent["passwordHash"].as_str().ok_or("passwordHash")?;
    let parsed_hash = PasswordHash::new(hash_str).map_err(|e| e.to_string())?;
    assert!(
        Argon2::default()
            .verify_password(b"  Pass1234  ", &parsed_hash)
            .is_ok()
    );
    assert!(
        Argon2::default()
            .verify_password(b"Pass1234", &parsed_hash)
            .is_err()
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_employee_rejects_duplicates_and_ignores_soft_deleted(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.create"]).await;
    let et_id = seeded_et_id(&pool, "PNS").await?;
    insert_employee_row(
        &pool,
        Uuid::new_v4(),
        Some("111222333"),
        Some("444555666"),
        et_id,
    )
    .await?;
    let del_id = insert_employee_row(
        &pool,
        Uuid::new_v4(),
        Some("999000111"),
        Some("888000222"),
        et_id,
    )
    .await?;
    sqlx::query("UPDATE employees SET deleted_at = now() WHERE id = $1")
        .bind(del_id)
        .execute(&pool)
        .await?;

    let app = make_app(pool, &mock.uri())?;
    let (st_nip, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Dup Nip",
            "nik": "3201011505800010",
            "nip": "111222333",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_nip, StatusCode::CONFLICT);

    let (st_nuptk, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Dup Nuptk",
            "nik": "3201011505800011",
            "nuptk": "444555666",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_nuptk, StatusCode::CONFLICT);

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("username", "taken-id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": true, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3201011505800013"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": Uuid::new_v4().to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3201011505800014"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(FreshAccountResponder)
        .mount(&mock)
        .await;

    let (st_id, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "username": "taken-id",
            "name": "Dup Id",
            "nik": "3201011505800012",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_id, StatusCode::CONFLICT);

    let (st_nik, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Dup Nik",
            "nik": "3201011505800013",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_nik, StatusCode::CONFLICT);

    let (st_ok, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Reuse SoftDeleted",
            "nik": "3201011505800014",
            "nip": "999000111",
            "nuptk": "888000222",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_employee_compensates_account_on_constraint_and_race_failure(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.create"]).await;
    let et_id = seeded_et_id(&pool, "PNS").await?;
    let colliding_uid = Uuid::new_v4();
    insert_employee_row(&pool, colliding_uid, None, None, et_id).await?;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": colliding_uid.to_string() }
        })))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{colliding_uid}/take-back")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri())?;
    let (st_409, _) = send_json(
        &app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Collide User",
            "nik": "3201011505800020",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await?;
    assert_eq!(st_409, StatusCode::CONFLICT);

    let race_et: Uuid = sqlx::query_scalar(
        "INSERT INTO employment_types (code, name) VALUES ('TMP_RACE', 'Tmp Race') RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let race_uid = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": race_uid.to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{race_uid}/take-back")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&mock)
        .await;

    let http = ServiceClient::build_http_client()?;
    let race_app = make_app_with_provisioning(
        pool.clone(),
        &mock.uri(),
        Arc::new(SoftDeleteAfterProvision {
            inner: HttpAccountProvisioning::new(
                ServiceClient::new(http, PROV_TOKEN.to_owned(), Duration::from_secs(3)),
                mock.uri(),
            ),
            pool,
            et_id: race_et,
        }),
    )?;
    let (st_404, _) = send_json(
        &race_app,
        Method::POST,
        "/employees",
        Some("tok"),
        Some(json!({
            "name": "Race Deleted ET",
            "nik": "3201011505800021",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": race_et
        })),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_employees_filters_sorts_and_returns_primary_position_only(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.read"]).await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let gty = seeded_et_id(&pool, "GTY").await?;
    let teacher = seeded_pos_id(&pool, "Guru").await?;
    let treasurer = seeded_pos_id(&pool, "Bendahara").await?;
    let educator_cat = seeded_cat_id(&pool, "EDUCATOR").await?;
    let d = jiff::civil::date(2024, 1, 1);

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let u3 = Uuid::new_v4();
    let e1 = insert_employee_row(&pool, u1, Some("NIP-Z"), Some("NUPTK-Z"), pns).await?;
    let e2 = insert_employee_row(&pool, u2, Some("NIP-A1"), None, gty).await?;
    let e3 = insert_employee_row(&pool, u3, None, Some("NUPTK-A2"), pns).await?;
    insert_emp_pos_row(&pool, e1, teacher, d, true).await?;
    insert_emp_pos_row(&pool, e1, treasurer, d, false).await?;
    insert_emp_pos_row(&pool, e2, treasurer, d, true).await?;
    insert_emp_pos_row(&pool, e2, teacher, d, false).await?;

    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                profile_json(u1, "zainab", "3201010000000001", true),
                profile_json(u2, "Ahmad", "3201010000000002", true),
                profile_json(u3, "ahmad", "3201010000000003", false)
            ]
        })))
        .mount(&mock)
        .await;
    let ay_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/employee-ids"))
        .and(query_param("academicYearId", ay_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [e1.to_string(), e2.to_string()]
        })))
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let (st, list) = send_json(&app, Method::GET, "/employees", Some("tok"), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["meta"], json!({ "total": 3, "page": 1, "limit": 10 }));
    let mut expected_ahmad = [e2, e3];
    expected_ahmad.sort();
    let got_ids: Vec<Uuid> = list["data"]
        .as_array()
        .ok_or("arr")?
        .iter()
        .map(|row| {
            row["id"]
                .as_str()
                .ok_or("id")
                .and_then(|s| Uuid::parse_str(s).map_err(|_| "uuid"))
        })
        .collect::<Result<_, _>>()?;
    assert_eq!(got_ids, vec![expected_ahmad[0], expected_ahmad[1], e1]);
    let z_positions = list["data"][2]["positions"].as_array().ok_or("pos")?;
    assert_eq!(z_positions.len(), 1);
    assert_eq!(z_positions[0]["position"]["name"], "Guru");

    let (_, by_cat) = send_json(
        &app,
        Method::GET,
        &format!("/employees?positionCategoryId={educator_cat}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(by_cat["meta"]["total"], 1);
    assert_eq!(by_cat["data"][0]["id"], e1.to_string());

    let (_, by_active) = send_json(
        &app,
        Method::GET,
        "/employees?isActive=false",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(by_active["meta"]["total"], 1);
    assert_eq!(by_active["data"][0]["id"], e3.to_string());

    let (_, by_search) = send_json(
        &app,
        Method::GET,
        "/employees?search=nuptk-a2",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(by_search["meta"]["total"], 1);
    assert_eq!(by_search["data"][0]["id"], e3.to_string());

    let (_, by_name) = send_json(
        &app,
        Method::GET,
        "/employees?search=ZAINAB",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(by_name["meta"]["total"], 1);
    assert_eq!(by_name["data"][0]["id"], e1.to_string());

    let (_, by_nip) = send_json(
        &app,
        Method::GET,
        "/employees?search=nip-a1",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(by_nip["meta"]["total"], 1);
    assert_eq!(by_nip["data"][0]["id"], e2.to_string());

    let (_, paged) = send_json(
        &app,
        Method::GET,
        "/employees?page=2&limit=1",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(paged["meta"], json!({ "total": 3, "page": 2, "limit": 1 }));
    assert_eq!(paged["data"][0]["id"], expected_ahmad[1].to_string());

    let (_, by_ay) = send_json(
        &app,
        Method::GET,
        &format!("/employees?academicYearId={ay_id}&employmentTypeId={gty}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(by_ay["meta"]["total"], 1);
    assert_eq!(by_ay["data"][0]["id"], e2.to_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn get_by_id_me_and_summary_respect_scoping_and_local_db_only(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let me_uid = Uuid::new_v4();
    let other_uid = Uuid::new_v4();
    mount_identity_for(
        &mock,
        me_uid,
        &[
            "employees.read",
            "employees.read-own",
            "employees.read-personal",
        ],
    )
    .await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let gty = seeded_et_id(&pool, "GTY").await?;
    let teacher = seeded_pos_id(&pool, "Guru").await?;
    let treasurer = seeded_pos_id(&pool, "Bendahara").await?;
    let d1 = jiff::civil::date(2023, 1, 1);
    let d2 = jiff::civil::date(2024, 1, 1);

    let e_me = insert_employee_row(&pool, me_uid, Some("NIP-ME"), None, pns).await?;
    let e_other = insert_employee_row(&pool, other_uid, None, None, gty).await?;
    insert_emp_pos_row(&pool, e_me, teacher, d1, true).await?;
    insert_emp_pos_row(&pool, e_me, treasurer, d2, false).await?;
    insert_emp_pos_row(&pool, e_other, treasurer, d1, true).await?;

    let profile_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(CountingProfilesResponder {
            calls: Arc::clone(&profile_hits),
            payload: json!([profile_json(me_uid, "Self User", "3201010000000099", true)]),
        })
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri())?;
    let (st_sum, sum) =
        send_json(&app, Method::GET, "/employees/summary", Some("tok"), None).await?;
    assert_eq!(st_sum, StatusCode::OK);
    assert_eq!(profile_hits.load(Ordering::SeqCst), 0);
    assert_eq!(sum["data"]["activeTotal"], 2);
    assert_eq!(
        sum["data"]["byEmploymentType"],
        json!([{ "name": "Guru Tetap Yayasan", "total": 1 }, { "name": "PNS", "total": 1 }])
    );
    assert_eq!(
        sum["data"]["byPositionCategory"],
        json!([{ "name": "Pendidik", "total": 1 }, { "name": "Tenaga Kependidikan", "total": 1 }])
    );

    let (st_me, me_body) = send_json(&app, Method::GET, "/employees/me", Some("tok"), None).await?;
    assert_eq!(st_me, StatusCode::OK);
    assert_eq!(me_body["data"]["id"], e_me.to_string());
    assert_eq!(
        me_body["data"]["positions"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(me_body["data"]["positions"][0]["isPrimary"], true);
    assert_eq!(me_body["data"]["personal"]["birthPlace"], "Bandung");
    assert_eq!(me_body["data"]["personal"]["birthDate"], "1985-04-10");
    assert_eq!(me_body["data"]["personal"]["email"], "emp@mts241.sch.id");
    assert_eq!(me_body["data"]["personal"]["phone"], "08123456789");

    let (st_by_id, id_body) = send_json(
        &app,
        Method::GET,
        &format!("/employees/{e_me}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st_by_id, StatusCode::OK);
    assert_eq!(id_body["data"]["personal"], me_body["data"]["personal"]);
    assert_eq!(
        id_body["data"]["positions"].as_array().map(Vec::len),
        Some(2)
    );

    let unlinked_mock = MockServer::start().await;
    mount_identity_for(&unlinked_mock, Uuid::new_v4(), &["employees.read-own"]).await;
    let unlinked_app = make_app(pool, &unlinked_mock.uri())?;
    let (st_404, _) = send_json(
        &unlinked_app,
        Method::GET,
        "/employees/me",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_employee_clears_nullable_fields_and_checks_active_uniqueness(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.update"]).await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let gty = seeded_et_id(&pool, "GTY").await?;
    let u1 = Uuid::new_v4();
    let e1 = insert_employee_row(&pool, u1, Some("NIP-1"), Some("NUPTK-1"), pns).await?;
    insert_employee_row(&pool, Uuid::new_v4(), Some("NIP-ACTIVE"), None, pns).await?;
    let del_e = insert_employee_row(&pool, Uuid::new_v4(), Some("NIP-DELETED"), None, pns).await?;
    sqlx::query("UPDATE employees SET deleted_at = now() WHERE id = $1")
        .bind(del_e)
        .execute(&pool)
        .await?;

    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [profile_json(u1, "Update Target", "3201010000000033", true)]
        })))
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let uri = format!("/employees/{e1}");
    let (st_409, _) = send_json(
        &app,
        Method::PATCH,
        &uri,
        Some("tok"),
        Some(json!({ "nip": "NIP-ACTIVE" })),
    )
    .await?;
    assert_eq!(st_409, StatusCode::CONFLICT);

    let (st_reuse, body_reuse) = send_json(
        &app,
        Method::PATCH,
        &uri,
        Some("tok"),
        Some(json!({ "nip": "NIP-DELETED", "employmentTypeId": gty })),
    )
    .await?;
    assert_eq!(st_reuse, StatusCode::OK);
    assert_eq!(body_reuse["data"]["nip"], "NIP-DELETED");
    assert_eq!(body_reuse["data"]["employmentType"]["code"], "GTY");

    let (st_clear, body_clear) = send_json(
        &app,
        Method::PATCH,
        &uri,
        Some("tok"),
        Some(json!({ "nip": null, "nuptk": "   " })),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert!(body_clear["data"]["nip"].is_null());
    assert!(body_clear["data"]["nuptk"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_profile_and_toggle_active_invalidate_profile_cache(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "employees.read",
            "employees.update",
            "employees.read-personal",
        ],
    )
    .await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let u1 = Uuid::new_v4();
    let e1 = insert_employee_row(&pool, u1, None, None, pns).await?;

    let batch_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(CountingProfilesResponder {
            calls: Arc::clone(&batch_hits),
            payload: json!([profile_json(u1, "Cached Name", "3201010000000044", true)]),
        })
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3201010000000045"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3201010000000046"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": Uuid::new_v4().to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{u1}/profile")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": Uuid::new_v4().to_string(),
                "userId": u1.to_string(),
                "name": "Updated Name",
                "nik": "3201010000000045",
                "gender": "FEMALE",
                "birthPlace": "Bandung",
                "birthDate": "1991-03-14",
                "email": "new@mts241.sch.id",
                "phone": "0811111111"
            }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{u1}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": u1.to_string(), "username": "emp-1", "isActive": false,
                "createdAt": "2026-01-01T00:00:00Z", "updatedAt": "2026-01-02T00:00:00Z" }
        })))
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let _ = send_json(
        &app,
        Method::GET,
        &format!("/employees/{e1}"),
        Some("tok"),
        None,
    )
    .await?;
    let _ = send_json(
        &app,
        Method::GET,
        &format!("/employees/{e1}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(batch_hits.load(Ordering::SeqCst), 1);

    let (st_dup_nik, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/employees/{e1}/profile"),
        Some("tok"),
        Some(json!({ "nik": "3201010000000046" })),
    )
    .await?;
    assert_eq!(st_dup_nik, StatusCode::CONFLICT);

    let (st_prof, prof_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/employees/{e1}/profile"),
        Some("tok"),
        Some(json!({
            "name": "Updated Name",
            "nik": "3201010000000045",
            "gender": "FEMALE",
            "birthPlace": "Bandung",
            "birthDate": "1991-03-14T00:00:00Z",
            "email": "new@mts241.sch.id",
            "phone": "0811111111",
            "religionId": "should-be-dropped",
            "npwp": "should-be-dropped"
        })),
    )
    .await?;
    assert_eq!(st_prof, StatusCode::OK);
    assert_eq!(prof_body["data"]["birthDate"], "1991-03-14");
    let reqs = mock.received_requests().await.ok_or("reqs")?;
    let patch_prof = reqs
        .iter()
        .find(|r| r.method == Method::PATCH && r.url.path() == format!("/accounts/{u1}/profile"))
        .ok_or("missing PATCH profile")?;
    let sent_prof: Value = serde_json::from_slice(&patch_prof.body)?;
    assert!(sent_prof.get("religionId").is_none());
    assert!(sent_prof.get("npwp").is_none());

    let _ = send_json(
        &app,
        Method::GET,
        &format!("/employees/{e1}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(batch_hits.load(Ordering::SeqCst), 2);

    let (st_tog, tog_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/employees/{e1}/toggle-active?isActive=false"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st_tog, StatusCode::OK);
    assert_eq!(tog_body["data"]["isActive"], false);

    let _ = send_json(
        &app,
        Method::GET,
        &format!("/employees/{e1}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(batch_hits.load(Ordering::SeqCst), 3);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_employee_compensates_on_503_and_accepts_upstream_404(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.read", "employees.delete"]).await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let u1 = Uuid::new_v4();
    let e1 = insert_employee_row(&pool, u1, Some("NIP-DEL"), None, pns).await?;

    let batch_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(CountingProfilesResponder {
            calls: Arc::clone(&batch_hits),
            payload: json!([profile_json(u1, "Delete Target", "3201010000000077", true)]),
        })
        .mount(&mock)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{u1}")))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{u1}")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&mock)
        .await;

    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), PROV_TOKEN.to_owned(), Duration::from_secs(3));
    let provisioning = Arc::new(HttpAccountProvisioning::new(
        ServiceClient::new(http, PROV_TOKEN.to_owned(), Duration::from_secs(3)),
        mock.uri(),
    ));
    let profile_lookup: Arc<dyn ProfileLookup<FullProfile>> =
        Arc::new(ProfileBatchClient::<FullProfile>::with_max_entries(
            client,
            mock.uri(),
            Duration::from_secs(60),
            2000,
        ));
    let app = make_app_with_ports(
        pool.clone(),
        &mock.uri(),
        provisioning,
        Arc::clone(&profile_lookup),
    )?;
    let uri = format!("/employees/{e1}");
    let (st_warm, _) = send_json(&app, Method::GET, &uri, Some("tok"), None).await?;
    assert_eq!(st_warm, StatusCode::OK);
    assert_eq!(batch_hits.load(Ordering::SeqCst), 1);

    let (st_503, _) = send_json(&app, Method::DELETE, &uri, Some("tok"), None).await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);

    let deleted_after_503: Option<jiff_sqlx::Timestamp> =
        sqlx::query_scalar("SELECT deleted_at FROM employees WHERE id = $1")
            .bind(e1)
            .fetch_one(&pool)
            .await?;
    assert!(deleted_after_503.is_none());

    let (st_204, _) = send_json(&app, Method::DELETE, &uri, Some("tok"), None).await?;
    assert_eq!(st_204, StatusCode::NO_CONTENT);
    let _ = profile_lookup.find_by_user_ids(&[u1]).await?;
    assert_eq!(batch_hits.load(Ordering::SeqCst), 2);
    let (st_404, _) = send_json(&app, Method::DELETE, &uri, Some("tok"), None).await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employee_positions_crud_guards_and_reassignment(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "employees.read",
            "employees.create",
            "employees.update",
            "employees.delete",
        ],
    )
    .await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let teacher = seeded_pos_id(&pool, "Guru").await?;
    let humas = seeded_pos_id(&pool, "Humas").await?;
    let cat = seeded_cat_id(&pool, "EDUCATOR").await?;
    let inactive_pos: Uuid = sqlx::query_scalar(
        "INSERT INTO positions (name, category_id, is_active) VALUES ('Arsip', $1, false) RETURNING id",
    )
    .bind(cat)
    .fetch_one(&pool)
    .await?;
    let e1 = insert_employee_row(&pool, Uuid::new_v4(), None, None, pns).await?;
    let app = make_app(pool, &mock.uri())?;
    let base = format!("/employee-positions?employeeId={e1}");

    let (st_missing_q, _) =
        send_json(&app, Method::GET, "/employee-positions", Some("tok"), None).await?;
    assert_eq!(st_missing_q, StatusCode::BAD_REQUEST);

    let (st_inact, _) = send_json(
        &app,
        Method::POST,
        &base,
        Some("tok"),
        Some(json!({ "positionId": inactive_pos, "hireDate": "2024-01-01" })),
    )
    .await?;
    assert_eq!(st_inact, StatusCode::BAD_REQUEST);

    let (st_c1, p1) = send_json(
        &app,
        Method::POST,
        &base,
        Some("tok"),
        Some(json!({ "positionId": teacher, "hireDate": "2024-01-01", "isPrimary": true })),
    )
    .await?;
    assert_eq!(st_c1, StatusCode::CREATED);
    assert_eq!(p1["data"]["hireDate"], "2024-01-01");
    let link1 = p1["data"]["id"].as_str().ok_or("id")?;

    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        &base,
        Some("tok"),
        Some(json!({ "positionId": teacher, "hireDate": "2024-02-01" })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_c2, p2) = send_json(
        &app,
        Method::POST,
        &base,
        Some("tok"),
        Some(json!({ "positionId": humas, "hireDate": "2024-06-01", "isPrimary": false })),
    )
    .await?;
    assert_eq!(st_c2, StatusCode::CREATED);
    let link2 = p2["data"]["id"].as_str().ok_or("id2")?;

    let (st_patch, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/employee-positions/{link2}?employeeId={e1}"),
        Some("tok"),
        Some(json!({ "hireDate": "2024-07-01T00:00:00Z", "isPrimary": true })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);
    assert_eq!(patched["data"]["hireDate"], "2024-07-01");
    assert_eq!(patched["data"]["isPrimary"], true);

    let (st_list, list) = send_json(&app, Method::GET, &base, Some("tok"), None).await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(list["data"][0]["id"], link2);
    assert_eq!(list["data"][0]["isPrimary"], true);
    assert_eq!(list["data"][1]["id"], link1);
    assert_eq!(list["data"][1]["isPrimary"], false);

    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/employee-positions/{link1}?employeeId={e1}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_reassign, _) = send_json(
        &app,
        Method::POST,
        &base,
        Some("tok"),
        Some(json!({ "positionId": teacher, "hireDate": "2025-01-01" })),
    )
    .await?;
    assert_eq!(st_reassign, StatusCode::CREATED);

    let (st_bad_link, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/employee-positions/{}?employeeId={e1}", Uuid::new_v4()),
        Some("tok"),
        Some(json!({ "isPrimary": true })),
    )
    .await?;
    assert_eq!(st_bad_link, StatusCode::NOT_FOUND);
    let (_, after_bad_patch) = send_json(&app, Method::GET, &base, Some("tok"), None).await?;
    assert_eq!(after_bad_patch["data"][0]["id"], link2);
    assert_eq!(after_bad_patch["data"][0]["isPrimary"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employee_positions_parallel_primary_posts_leave_single_primary(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, &["employees.create"]).await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let emp_id = insert_employee_row(&pool, Uuid::new_v4(), None, None, pns).await?;
    let pos_ids = vec![
        seeded_pos_id(&pool, "Guru").await?,
        seeded_pos_id(&pool, "Humas").await?,
        seeded_pos_id(&pool, "Laboran").await?,
        seeded_pos_id(&pool, "Pustakawan").await?,
    ];
    let app = make_app(pool.clone(), &mock.uri())?;
    let uri = format!("/employee-positions?employeeId={emp_id}");

    let mut handles = Vec::new();
    for pos_id in pos_ids {
        let app_c = app.clone();
        let uri_c = uri.clone();
        handles.push(tokio::spawn(async move {
            send_json(
                &app_c,
                Method::POST,
                &uri_c,
                Some("tok"),
                Some(json!({
                    "positionId": pos_id,
                    "hireDate": "2025-01-01",
                    "isPrimary": true
                })),
            )
            .await
            .map(|(st, _)| st)
            .map_err(|err| err.to_string())
        }));
    }
    for handle in handles {
        let status = handle.await??;
        assert_eq!(status, StatusCode::CREATED);
    }

    let primary_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM employee_positions
         WHERE employee_id = $1 AND deleted_at IS NULL AND is_primary = true",
    )
    .bind(emp_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(primary_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_routes_require_provisioning_token(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    let id = Uuid::new_v4();
    let routes = vec![
        (Method::GET, "/employees/public-summary".to_owned(), None),
        (Method::GET, "/employees/directory".to_owned(), None),
        (
            Method::POST,
            "/employees/by-ids".to_owned(),
            Some(json!({ "ids": [] })),
        ),
        (
            Method::GET,
            format!("/employees/by-user/{id}/numbers"),
            None,
        ),
        (Method::GET, format!("/employees/by-user/{id}"), None),
        (Method::GET, format!("/employees/{id}/exists"), None),
    ];
    for (m, uri, payload) in routes {
        let (s_missing, _) = send_req(&app, m.clone(), &uri, None, None, payload.clone()).await?;
        assert_eq!(
            s_missing,
            StatusCode::UNAUTHORIZED,
            "missing token {m} {uri}"
        );
        let (s_wrong, _) = send_req(&app, m.clone(), &uri, None, Some("wrong"), payload).await?;
        assert_eq!(s_wrong, StatusCode::UNAUTHORIZED, "wrong token {m} {uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_endpoints_return_exact_consumer_contracts(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let kepmad = seeded_pos_id(&pool, "Kepala Madrasah").await?;
    let wakamad = seeded_pos_id(&pool, "Wakamad Kurikulum").await?;
    let teacher = seeded_pos_id(&pool, "Guru").await?;
    let operator = seeded_pos_id(&pool, "Operator").await?;
    let d1 = jiff::civil::date(2023, 1, 1);
    let d2 = jiff::civil::date(2024, 1, 1);

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let u_del = Uuid::new_v4();
    let e1 = insert_employee_row(&pool, u1, Some("NIP-1"), Some("NUPTK-1"), pns).await?;
    let e2 = insert_employee_row(&pool, u2, None, None, pns).await?;
    let e_del = insert_employee_row(&pool, u_del, Some("NIP-DEL"), None, pns).await?;
    sqlx::query("UPDATE employees SET deleted_at = now() WHERE id = $1")
        .bind(e_del)
        .execute(&pool)
        .await?;
    insert_emp_pos_row(&pool, e1, wakamad, d2, false).await?;
    insert_emp_pos_row(&pool, e1, teacher, d1, true).await?;
    insert_emp_pos_row(&pool, e2, kepmad, d1, true).await?;
    insert_emp_pos_row(&pool, e2, operator, d2, false).await?;

    let app = make_app(pool, &mock.uri())?;
    let (st_u, by_user) = send_req(
        &app,
        Method::GET,
        &format!("/employees/by-user/{u1}"),
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(by_user["data"]["employeeId"], e1.to_string());

    let (_, missing_u) = send_req(
        &app,
        Method::GET,
        &format!("/employees/by-user/{u_del}"),
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert!(missing_u["data"]["employeeId"].is_null());

    let (_, numbers) = send_req(
        &app,
        Method::GET,
        &format!("/employees/by-user/{u1}/numbers"),
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(
        numbers["data"],
        json!({ "nip": "NIP-1", "nuptk": "NUPTK-1" })
    );

    let (st_del_num, del_numbers) = send_req(
        &app,
        Method::GET,
        &format!("/employees/by-user/{u_del}/numbers"),
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_del_num, StatusCode::OK);
    assert_eq!(del_numbers["data"], json!({ "nip": null, "nuptk": null }));

    let (_, ex_ok) = send_req(
        &app,
        Method::GET,
        &format!("/employees/{e1}/exists"),
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(ex_ok["data"]["exists"], true);
    let (_, ex_del) = send_req(
        &app,
        Method::GET,
        &format!("/employees/{e_del}/exists"),
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(ex_del["data"]["exists"], false);

    let (_, dir) = send_req(
        &app,
        Method::GET,
        "/employees/directory",
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    let dir_items = dir["data"].as_array().ok_or("dir")?;
    assert_eq!(dir_items.len(), 2);
    for (employee, user) in [(e1, u1), (e2, u2)] {
        let of_user = |item: &&Value| item["userId"] == user.to_string();
        let row = dir_items.iter().find(of_user).ok_or("no row")?;
        assert_eq!(row["id"], employee.to_string());
    }
    let is_e1 = |item: &&Value| item["id"] == e1.to_string();
    let e1_entry = dir_items.iter().find(is_e1).ok_or("e1 in dir")?;
    assert_eq!(e1_entry["positions"], json!(["Guru", "Wakamad Kurikulum"]));
    let codes = json!(["EDUCATOR", "LEADERSHIP"]);
    assert_eq!(e1_entry["categoryCodes"], codes);

    let (_, by_ids) = send_req(
        &app,
        Method::POST,
        "/employees/by-ids",
        None,
        Some(PROV_TOKEN),
        Some(json!({ "ids": [e1, e_del, Uuid::new_v4()] })),
    )
    .await?;
    assert_eq!(
        by_ids["data"],
        json!([{ "id": e1, "userId": u1, "nip": "NIP-1" }])
    );

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_501, _) = send_req(
        &app,
        Method::POST,
        "/employees/by-ids",
        None,
        Some(PROV_TOKEN),
        Some(json!({ "ids": too_many })),
    )
    .await?;
    assert_eq!(st_501, StatusCode::BAD_REQUEST);

    let (_, pub_sum) = send_req(
        &app,
        Method::GET,
        "/employees/public-summary",
        None,
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(pub_sum["data"]["totalEmployees"], 2);
    assert_eq!(pub_sum["data"]["teacherCount"], 1);
    assert_eq!(pub_sum["data"]["staffCount"], 1);
    assert_eq!(
        pub_sum["data"]["leadership"],
        json!([
            { "userId": u2, "positionName": "Kepala Madrasah" },
            { "userId": u1, "positionName": "Wakamad Kurikulum" }
        ])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reference_soft_deletes_serialize_with_employee_and_position_writes(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &[
            "employment-types.create",
            "employment-types.delete",
            "positions.create",
            "positions.delete",
            "employees.create",
        ],
    )
    .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(FreshAccountResponder)
        .mount(&mock)
        .await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri())?;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let cat = seeded_cat_id(&pool, "EDUCATOR").await?;
    let emp = insert_employee_row(&pool, Uuid::new_v4(), None, None, pns).await?;

    for idx in 0..4 {
        let (_, et) = send_json(
            &app,
            Method::POST,
            "/employment-types",
            Some("tok"),
            Some(json!({ "code": format!("RC_ET_{idx}"), "name": format!("Race ET {idx}") })),
        )
        .await?;
        let et_id = et["data"]["id"].as_str().ok_or("et id")?;
        let emp_body = json!({
            "name": format!("Race Emp {idx}"),
            "nik": format!("320101999900000{idx}"),
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        });
        let et_delete_uri = format!("/employment-types/{et_id}");
        let (c_res, d_res) = tokio::join!(
            send_json(
                &app,
                Method::POST,
                "/employees",
                Some("tok"),
                Some(emp_body)
            ),
            send_json(&app, Method::DELETE, &et_delete_uri, Some("tok"), None),
        );
        let (st_c, _) = c_res?;
        let (st_d, _) = d_res?;
        assert!(
            (st_c == StatusCode::CREATED && st_d == StatusCode::CONFLICT)
                || (st_c == StatusCode::NOT_FOUND && st_d == StatusCode::NO_CONTENT),
            "unexpected et race: create={st_c}, delete={st_d}"
        );

        let (_, pos) = send_json(
            &app,
            Method::POST,
            "/positions",
            Some("tok"),
            Some(json!({ "name": format!("Race Pos {idx}"), "categoryId": cat })),
        )
        .await?;
        let pos_id = pos["data"]["id"].as_str().ok_or("pos id")?;
        let link_body = json!({ "positionId": pos_id, "hireDate": "2025-01-01" });
        let link_uri = format!("/employee-positions?employeeId={emp}");
        let pos_delete_uri = format!("/positions/{pos_id}");
        let (lc_res, pd_res) = tokio::join!(
            send_json(&app, Method::POST, &link_uri, Some("tok"), Some(link_body)),
            send_json(&app, Method::DELETE, &pos_delete_uri, Some("tok"), None),
        );
        let (st_lc, _) = lc_res?;
        let (st_pd, _) = pd_res?;
        assert!(
            (st_lc == StatusCode::CREATED && st_pd == StatusCode::CONFLICT)
                || (st_lc == StatusCode::NOT_FOUND && st_pd == StatusCode::NO_CONTENT),
            "unexpected pos race: assign={st_lc}, delete={st_pd}"
        );
    }

    let orphan_emps: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM employees e
         JOIN employment_types et ON et.id = e.employment_type_id
         WHERE e.deleted_at IS NULL AND et.deleted_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await?;
    let orphan_links: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM employee_positions ep
         JOIN positions p ON p.id = ep.position_id
         WHERE ep.deleted_at IS NULL AND p.deleted_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(orphan_emps, 0);
    assert_eq!(orphan_links, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_position_succeeds_after_assigned_employee_soft_deleted(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        &["positions.create", "positions.delete", "employees.delete"],
    )
    .await;
    let pns = seeded_et_id(&pool, "PNS").await?;
    let cat = seeded_cat_id(&pool, "EDUCATOR").await?;
    let u1 = Uuid::new_v4();
    let e1 = insert_employee_row(&pool, u1, None, None, pns).await?;

    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{u1}")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri())?;
    let (st_pos, pos_body) = send_json(
        &app,
        Method::POST,
        "/positions",
        Some("tok"),
        Some(json!({ "name": "Temporary Role", "categoryId": cat })),
    )
    .await?;
    assert_eq!(st_pos, StatusCode::CREATED);
    let pos_id_str = pos_body["data"]["id"].as_str().ok_or("pos id")?;
    let pos_id = Uuid::parse_str(pos_id_str)?;
    let d = jiff::civil::date(2025, 1, 1);
    insert_emp_pos_row(&pool, e1, pos_id, d, true).await?;

    let pos_uri = format!("/positions/{pos_id}");
    let (st_in_use, _) = send_json(&app, Method::DELETE, &pos_uri, Some("tok"), None).await?;
    assert_eq!(st_in_use, StatusCode::CONFLICT);

    let (st_del_emp, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/employees/{e1}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st_del_emp, StatusCode::NO_CONTENT);

    let (st_del_pos, _) = send_json(&app, Method::DELETE, &pos_uri, Some("tok"), None).await?;
    assert_eq!(st_del_pos, StatusCode::NO_CONTENT);
    Ok(())
}
