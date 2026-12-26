use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use finance_service::app::build_router;
use finance_service::clients::academic_lookup::HttpAcademicLookup;
use finance_service::clients::admission_lookup::HttpAdmissionLookup;
use finance_service::clients::admission_payments::HttpAdmissionPayments;
use finance_service::clients::identity_lookup::HttpIdentityLookup;
use finance_service::clients::payroll_runs::HttpPayrollRuns;
use finance_service::clients::student_lookup::{HttpStudentLookup, StudentLookupPort};
use finance_service::state::FinanceState;
use serde_json::{Value, json};
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOTAL: usize = 450;

struct Treasurer;

#[async_trait]
impl IdentityPort for Treasurer {
    async fn resolve(&self, _token: &str) -> Result<Option<Identity>, AppError> {
        Ok(Some(Identity {
            user_id: Uuid::nil().to_string(),
            username: "treasurer".to_owned(),
            session_id: "session".to_owned(),
            roles: Vec::new(),
            permissions: [
                "finance-reports.read",
                "finance-bills.create",
                "finance-funds.read",
            ]
            .map(str::to_owned)
            .to_vec(),
        }))
    }
}

struct NoStorage;

#[async_trait]
impl ObjectStoragePort for NoStorage {
    async fn put(&self, _: &str, _: Vec<u8>, _: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _: &str) -> Result<(), AppError> {
        Ok(())
    }
}

fn page_of(rows: &[Value], request: &wiremock::Request, broken: Option<usize>) -> ResponseTemplate {
    let number = |name: &str| {
        let mut pairs = request.url.query_pairs();
        let text = pairs.find(|(key, _)| key == name)?.1;
        text.parse::<usize>().ok()
    };
    let (Some(page), Some(limit)) = (number("page"), number("limit")) else {
        return ResponseTemplate::new(400);
    };
    if limit > 100 || broken == Some(page) {
        return ResponseTemplate::new(500);
    }
    let data: Vec<&Value> = rows.iter().skip((page - 1) * limit).take(limit).collect();
    let meta = json!({ "total": rows.len(), "page": page, "limit": limit });
    ResponseTemplate::new(200).set_body_json(json!({ "data": data, "meta": meta }))
}

async fn start_school(broken: Option<usize>) -> MockServer {
    let server = MockServer::start().await;
    let students: Vec<Value> = (1..=TOTAL)
        .map(|n| {
            json!({
                "id": Uuid::new_v4(), "userId": Uuid::new_v4(), "nis": format!("24{n:04}"),
                "nisn": format!("00{n:04}"), "status": "ACTIVE", "name": format!("Siswa {n}"),
                "username": format!("24{n:04}"), "isActive": true
            })
        })
        .collect();
    let applicants: Vec<Value> = (1..=TOTAL)
        .map(|n| {
            json!({
                "id": Uuid::new_v4(), "userId": Uuid::new_v4(), "fullName": format!("Calon {n}"),
                "registrationNumber": format!("PPDB-{n}"), "status": "ACCEPTED",
                "waveId": Uuid::nil()
            })
        })
        .collect();
    for (endpoint, rows) in [
        ("/students/options", students),
        ("/admissions/internal/applications", applicants),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(move |request: &wiremock::Request| page_of(&rows, request, broken))
            .mount(&server)
            .await;
    }
    server
}

fn build_app(pool: PgPool, uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let timeout = Duration::from_secs(5);
    let client = ServiceClient::new(http.clone(), "token".to_owned(), timeout);
    let names = Arc::new(HttpIdentityLookup::new(client.clone(), uri));
    let admission = Some(uri.to_owned());
    Ok(build_router(FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(Treasurer),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            uri,
            "token".to_owned(),
            timeout,
        )),
        storage: Arc::new(NoStorage),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), uri)),
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), uri, names.clone())),
        identity_lookup: names,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), uri)),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(client.clone(), admission.clone())),
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, admission)),
    }))
}

async fn send(
    app: &Router,
    request: axum::http::request::Builder,
    body: Body,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = request
        .header("authorization", "Bearer treasurer")
        .header("content-type", "application/json")
        .body(body)?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 8 << 20).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

async fn bill_everyone(
    pool: &PgPool,
    app: &Router,
) -> Result<(StatusCode, i64), Box<dyn std::error::Error>> {
    let fee: Uuid = sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
        .fetch_one(pool)
        .await?;
    let body = json!({
        "feeTypeId": fee, "academicYearId": Uuid::new_v4(), "periodYear": 2026,
        "periodMonth": 10, "issueDate": "2026-10-01", "dueDate": "2026-10-10"
    });
    let request = Request::post("/finance-bills/bulk-spp");
    let (status, _) = send(app, request, Body::from(body.to_string())).await?;
    let bills = sqlx::query_scalar("SELECT count(*) FROM student_bills")
        .fetch_one(pool)
        .await?;
    Ok((status, bills))
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_spp_bills_every_student_of_the_school(pool: PgPool) -> TestResult {
    let server = start_school(None).await;
    let app = build_app(pool.clone(), &server.uri())?;
    let (status, bills) = bill_everyone(&pool, &app).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(usize::try_from(bills)?, TOTAL);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_spp_bills_nobody_when_one_page_fails(pool: PgPool) -> TestResult {
    let server = start_school(Some(4)).await;
    let app = build_app(pool.clone(), &server.uri())?;
    let (status, bills) = bill_everyone(&pool, &app).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(bills, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_spp_bills_nobody_when_one_bill_fails(pool: PgPool) -> TestResult {
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_fourth_bill() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN \
           IF (SELECT count(*) FROM student_bills) >= 3 THEN RAISE EXCEPTION 'broken'; END IF; \
           RETURN NEW; \
         END $$; \
         CREATE TRIGGER refuse_fourth_bill BEFORE INSERT ON student_bills \
         FOR EACH ROW EXECUTE FUNCTION refuse_fourth_bill();",
    )
    .execute(&pool)
    .await?;
    let server = start_school(None).await;
    let app = build_app(pool.clone(), &server.uri())?;
    let (status, bills) = bill_everyone(&pool, &app).await?;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(bills, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn references_answer_one_page_at_a_time(pool: PgPool) -> TestResult {
    let server = start_school(None).await;
    let app = build_app(pool, &server.uri())?;
    for (list, field, first) in [
        ("students", "fullName", "Siswa 401"),
        ("applicants", "fullName", "Calon 401"),
    ] {
        let uri = format!("/finance-references/{list}?page=5&limit=100");
        let (status, body) = send(&app, Request::get(&uri), Body::empty()).await?;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(body["data"].as_array().map(Vec::len), Some(50), "{uri}");
        assert_eq!(body["data"][0][field], first, "{uri}");
        assert_eq!(
            body["meta"],
            json!({ "total": TOTAL, "page": 5, "limit": 100 })
        );

        let uri = format!("/finance-references/{list}?limit=1000");
        let (status, body) = send(&app, Request::get(&uri), Body::empty()).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(body["code"], "INVALID_PAGINATION", "{uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn one_request_answers_the_categories_of_every_fund(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri())?;
    let funds: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO transaction_categories (fund_id, code, name, direction, coa_account_id)
         SELECT id, 'BATCH', 'Batch', 'INFLOW', (SELECT id FROM accounts LIMIT 1) FROM funds
         WHERE code IN ('SPP', 'TABUNGAN') RETURNING fund_id",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(funds.len(), 2);
    let asked = Request::get("/finance-funds/categories");
    let (status, body) = send(&app, asked, Body::empty()).await?;
    assert_eq!(status, StatusCode::OK);
    let rows = body["data"].as_array().ok_or("no categories")?;
    for fund in funds {
        assert!(rows.iter().any(|row| row["fundId"] == json!(fund)));
    }
    Ok(())
}

#[tokio::test]
async fn many_students_come_in_batches_with_their_names() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/students/by-user-ids"))
        .respond_with(|request: &wiremock::Request| {
            let asked: Value = request.body_json().unwrap_or_default();
            let ids = asked["userIds"].as_array().cloned().unwrap_or_default();
            let rows: Vec<Value> = ids
                .iter()
                .map(|id| {
                    json!({
                        "id": id, "userId": id, "nis": "1", "nisn": "1",
                        "status": "ACTIVE", "name": "Siti"
                    })
                })
                .collect();
            ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
        })
        .expect(2)
        .mount(&server)
        .await;
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, "token".to_owned(), Duration::from_secs(5));
    let names = Arc::new(HttpIdentityLookup::new(client.clone(), server.uri()));
    let students = HttpStudentLookup::new(client, server.uri(), names);

    let asked: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    assert_eq!(students.find_by_user_ids(&asked).await?.len(), 501);
    assert_eq!(students.find_by_user_ids(&[]).await?, Vec::new());
    Ok(())
}
