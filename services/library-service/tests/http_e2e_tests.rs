use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use library_service::app::build_router;
use library_service::clients::academic_lookup::HttpAcademicLookup;
use library_service::clients::employee_lookup::HttpEmployeeLookup;
use library_service::clients::profile_lookup::HttpProfileLookup;
use library_service::clients::student_lookup::HttpStudentLookup;
use library_service::modules::catalog::domain::{AcquisitionSource, CopyCondition};
use library_service::modules::catalog::{
    CreateCopyInput, CreateTitleInput, create_copy, create_title, list_categories,
};
use library_service::state::LibraryState;
use serde_json::{Value, json};
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::service_client::ServiceClient;
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "http_e2e_tests/public_titles.rs"]
mod public_titles;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = LibraryState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-123".to_owned(),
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
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client,
            mock_uri.to_owned(),
            Duration::from_secs(60),
        )),
    };
    Ok(build_router(state))
}

async fn send_json(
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
    if let Some(p) = prov {
        req = req.header("x-provisioning-token", p);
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
    Ok((status, serde_json::from_slice(&bytes).unwrap_or_default()))
}

async fn mount_identity(server: &MockServer, user_id: Uuid, roles: &[&str], perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "user@mts241",
                "sessionId": "sess-1",
                "roles": roles,
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_json(server: &MockServer, verb: &str, route: String, body: Value) {
    Mock::given(method(verb))
        .and(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

async fn mount_name(server: &MockServer, user_id: Uuid, name: &str) {
    let body = json!({ "data": [{ "userId": user_id, "username": "user", "isActive": true, "name": name }] });
    mount_json(server, "POST", "/profiles/names".to_owned(), body).await;
}

async fn mount_student(server: &MockServer, id: Uuid) {
    let body = json!({ "data": { "studentId": id, "status": "ACTIVE" } });
    mount_json(server, "GET", format!("/students/by-user/{id}"), body).await;
}

async fn seed_copy(pool: &PgPool, code: &str) -> Result<(), Box<dyn std::error::Error>> {
    let cats = list_categories(pool).await?;
    let title = create_title(
        pool,
        CreateTitleInput {
            category_id: cats[0].id,
            title: format!("Buku {code}"),
            author: "Penulis".to_owned(),
            publisher: None,
            publish_year: Some(2026),
            isbn: None,
            ddc_code: None,
            shelf_location: None,
            language: None,
            description: None,
        },
    )
    .await?;
    create_copy(
        pool,
        title.id,
        CreateCopyInput {
            copy_code: code.to_owned(),
            condition: CopyCondition::Good,
            acquisition_source: AcquisitionSource::Bos,
            acquired_at: None,
            notes: None,
        },
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_fails_closed_503_and_enforces_401_403_and_super_admin(pool: PgPool) -> TestResult {
    let down = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&down)
        .await;
    let down_app = make_app(pool.clone(), &down.uri())?;
    let (s503, _) = send_json(
        &down_app,
        Method::GET,
        "/library/dashboard",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s503, StatusCode::SERVICE_UNAVAILABLE);

    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        Uuid::new_v4(),
        &["STUDENT"],
        &["library-catalog.read"],
    )
    .await;
    let app = make_app(pool.clone(), &mock.uri())?;
    let (s403, _) = send_json(
        &app,
        Method::GET,
        "/library/dashboard",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s403, StatusCode::FORBIDDEN);

    let super_mock = MockServer::start().await;
    mount_identity(&super_mock, Uuid::new_v4(), &["SUPER_ADMIN"], &[]).await;
    let super_app = make_app(pool, &super_mock.uri())?;
    let (s200, body) = send_json(
        &super_app,
        Method::GET,
        "/library/dashboard",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s200, StatusCode::OK);
    assert_eq!(body["data"]["activeLoans"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn borrow_survives_audit_outage_and_me_library_is_isolated(pool: PgPool) -> TestResult {
    seed_copy(&pool, "E2E-001").await?;
    let student_a = Uuid::new_v4();
    let student_b = Uuid::new_v4();
    let librarian = Uuid::new_v4();
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        librarian,
        &["LIBRARIAN"],
        &["library-loans.manage", "library-loans.read"],
    )
    .await;
    mount_name(&mock, librarian, "Petugas Perpustakaan").await;
    mount_student(&mock, student_a).await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri())?;
    let (status, loan) = send_json(
        &app,
        Method::POST,
        "/library/loans",
        Some("tok"),
        None,
        Some(json!({ "copyCode": "E2E-001", "borrowerUserId": student_a, "borrowerType": "STUDENT" })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(loan["data"]["issuedByName"], "Petugas Perpustakaan");
    assert_eq!(loan["data"]["returnedByName"], Value::Null);

    let mock_a = MockServer::start().await;
    mount_name(&mock_a, librarian, "Petugas Perpustakaan").await;
    mount_identity(
        &mock_a,
        student_a,
        &["STUDENT"],
        &["library-loans.read-own"],
    )
    .await;
    let app_a = make_app(pool.clone(), &mock_a.uri())?;
    let (sa, body_a) = send_json(
        &app_a,
        Method::GET,
        "/me/library/loans",
        Some("ta"),
        None,
        None,
    )
    .await?;
    assert_eq!(sa, StatusCode::OK);
    assert_eq!(body_a["meta"]["total"], 1);
    assert_eq!(body_a["data"][0]["issuedByName"], Value::Null);

    let mock_b = MockServer::start().await;
    mount_identity(
        &mock_b,
        student_b,
        &["STUDENT"],
        &["library-loans.read-own"],
    )
    .await;
    let app_b = make_app(pool, &mock_b.uri())?;
    let (sb, body_b) = send_json(
        &app_b,
        Method::GET,
        "/me/library/loans",
        Some("tb"),
        None,
        None,
    )
    .await?;
    assert_eq!(sb, StatusCode::OK);
    assert_eq!(body_b["meta"]["total"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn clearance_classroom_internal_and_references_work_end_to_end(pool: PgPool) -> TestResult {
    seed_copy(&pool, "CLR-001").await?;
    let s_blocked = Uuid::new_v4();
    let s_clear = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        Uuid::new_v4(),
        &["LIBRARIAN"],
        &[
            "library-loans.manage",
            "library-clearance.read",
            "library-loans.read",
        ],
    )
    .await;
    mount_student(&mock, s_blocked).await;
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": semester_id, "academicYearId": semester_id, "academicYearName": "2026/2027", "typeId": null, "typeCode": "ODD", "typeName": "Ganjil", "isActive": true, "startDate": null, "endDate": null, "sequence": 1 }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{classroom_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": Uuid::new_v4(), "classroomId": classroom_id, "semesterId": semester_id, "studentId": s_blocked, "studentUserId": s_blocked, "studentNis": "001", "studentName": "Ali" },
                { "id": Uuid::new_v4(), "classroomId": classroom_id, "semesterId": semester_id, "studentId": s_clear, "studentUserId": s_clear, "studentNis": "002", "studentName": "Budi" }
            ]
        })))
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let (sc, _) = send_json(
        &app,
        Method::POST,
        "/library/loans",
        Some("tok"),
        None,
        Some(json!({ "copyCode": "CLR-001", "borrowerUserId": s_blocked, "borrowerType": "STUDENT" })),
    )
    .await?;
    assert_eq!(sc, StatusCode::CREATED);

    let (s_cls, cls) = send_json(
        &app,
        Method::GET,
        &format!("/library/clearance/classrooms/{classroom_id}"),
        Some("tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_cls, StatusCode::OK);
    assert_eq!(cls["data"]["blockedCount"], 1);
    assert_eq!(cls["data"]["clearCount"], 1);

    let (s_unauth, _) = send_json(
        &app,
        Method::POST,
        "/internal/library/clearance/check",
        None,
        Some("wrong"),
        Some(json!({ "userIds": [s_blocked, s_clear] })),
    )
    .await?;
    assert_eq!(s_unauth, StatusCode::UNAUTHORIZED);

    let (s_int, batch) = send_json(
        &app,
        Method::POST,
        "/internal/library/clearance/check",
        None,
        Some("prov-123"),
        Some(json!({ "userIds": [s_blocked, s_clear] })),
    )
    .await?;
    assert_eq!(s_int, StatusCode::OK);
    assert_eq!(batch["data"].as_array().map(Vec::len), Some(2));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reference_routes_and_policy_audit_match_real_upstream_contracts(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let semester_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let emp_user = Uuid::new_v4();
    let emp_no_profile = Uuid::new_v4();
    mount_identity(
        &mock,
        Uuid::new_v4(),
        &["LIBRARIAN"],
        &[
            "library-clearance.read",
            "library-loans.read",
            "library-policies.manage",
        ],
    )
    .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": semester_id, "academicYearId": semester_id, "academicYearName": "2026/2027", "typeId": null, "typeCode": "EVEN", "typeName": "Genap", "isActive": true, "startDate": null, "endDate": null, "sequence": 2 }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": classroom_id, "code": "8B", "name": null, "gradeId": classroom_id, "academicYearId": semester_id, "capacity": 30, "gradeLevel": 8, "gradeName": "Kelas 8" }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "id": emp_user, "userId": emp_user }, { "id": emp_no_profile, "userId": emp_no_profile }] })),
        )
        .mount(&mock)
        .await;
    mount_name(&mock, emp_user, "Ustadzah Sari").await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .and(wiremock::matchers::body_partial_json(
            json!({ "action": "library-policies.update", "resourceId": null }),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&mock)
        .await;

    let app = make_app(pool, &mock.uri())?;
    let (s_sem, sem) = send_json(
        &app,
        Method::GET,
        "/library/references/semesters",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_sem, StatusCode::OK);
    assert_eq!(sem["data"][0]["name"], "Genap 2026/2027");

    let (s_cls, cls) = send_json(
        &app,
        Method::GET,
        "/library/references/classrooms",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_cls, StatusCode::OK);
    assert_eq!(cls["data"][0]["name"], "8B");

    let (s_emp, emp) = send_json(
        &app,
        Method::GET,
        "/library/references/borrowers?borrowerType=EMPLOYEE&search=Sari",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_emp, StatusCode::OK);
    assert_eq!(emp["data"][0]["displayName"], "Ustadzah Sari");

    let (s_all_emp, all_emp) = send_json(
        &app,
        Method::GET,
        "/library/references/borrowers?borrowerType=EMPLOYEE",
        Some("t"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_all_emp, StatusCode::OK);
    assert_eq!(all_emp["data"].as_array().map(Vec::len), Some(2));

    let (s_pol, _) = send_json(
        &app,
        Method::PATCH,
        "/library/policies/STUDENT",
        Some("t"),
        None,
        Some(json!({ "maxActiveLoans": 4, "loanDurationDays": 7, "maxRenewals": 1, "renewalDurationDays": 7, "dailyFineRupiah": 500, "blockBorrowOnOverdue": true, "blockBorrowOnUnpaidFine": false })),
    )
    .await?;
    assert_eq!(s_pol, StatusCode::OK);
    Ok(())
}

async fn seed_nullable_title_and_copy(
    pool: &PgPool,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let cats = list_categories(pool).await?;
    let title = create_title(
        pool,
        CreateTitleInput {
            category_id: cats[0].id,
            title: "Fiqih Lengkap".to_owned(),
            author: "Ustadz B".to_owned(),
            publisher: Some("Persis".to_owned()),
            publish_year: Some(2024),
            isbn: Some("978-602-9999".to_owned()),
            ddc_code: Some("2X4".to_owned()),
            shelf_location: Some("C-1".to_owned()),
            language: Some("id".to_owned()),
            description: Some("Catatan lama".to_owned()),
        },
    )
    .await?;
    let copy = create_copy(
        pool,
        title.id,
        CreateCopyInput {
            copy_code: "FQH-001".to_owned(),
            condition: CopyCondition::Good,
            acquisition_source: AcquisitionSource::Bos,
            acquired_at: None,
            notes: Some("Sampul plastik".to_owned()),
        },
    )
    .await?;
    Ok((title.id, copy.id))
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_title_and_copy_can_clear_nullable_fields_via_http(pool: PgPool) -> TestResult {
    let (title_id, copy_id) = seed_nullable_title_and_copy(&pool).await?;
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        Uuid::new_v4(),
        &["LIBRARIAN"],
        &["library-catalog.manage", "library-catalog.read"],
    )
    .await;
    let app = make_app(pool, &mock.uri())?;

    let (st, patched_title) = send_json(
        &app,
        Method::PATCH,
        &format!("/library/titles/{title_id}"),
        Some("t"),
        None,
        Some(json!({ "publisher": null, "publishYear": null, "isbn": "", "description": "   " })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(patched_title["data"]["publisher"].is_null());
    assert!(patched_title["data"]["publishYear"].is_null());
    assert!(patched_title["data"]["isbn"].is_null());
    assert!(patched_title["data"]["description"].is_null());
    assert_eq!(patched_title["data"]["ddcCode"], "2X4");
    assert_eq!(patched_title["data"]["shelfLocation"], "C-1");

    let (sc, patched_copy) = send_json(
        &app,
        Method::PATCH,
        &format!("/library/copies/{copy_id}"),
        Some("t"),
        None,
        Some(json!({ "notes": null })),
    )
    .await?;
    assert_eq!(sc, StatusCode::OK);
    assert!(patched_copy["data"]["notes"].is_null());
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

    let status = std::process::Command::new(env!("CARGO_BIN_EXE_library-service"))
        .env_clear()
        .env("DATABASE_URL", isolated_url)
        .arg("--migrate")
        .status()?;
    assert!(
        status.success(),
        "--migrate should not require upstream service URLs"
    );
    Ok(())
}
