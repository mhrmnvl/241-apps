#![allow(dead_code, reason = "shared helpers for payment tests")]

use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::build_router;
use finance_service::clients::admission_lookup::HttpAdmissionLookup;
use finance_service::clients::admission_payments::HttpAdmissionPayments;
use finance_service::clients::identity_lookup::SchoolProfileRef;
use finance_service::clients::payroll_runs::HttpPayrollRuns;
use finance_service::clients::student_lookup::{StudentLookupRef, StudentStatusFilter};
use finance_service::state::FinanceState;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use super::fakes::*;

pub(crate) fn identity_with_perms(user_id: Uuid, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: format!("user-{user_id}@mts241.sch.id"),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

pub(crate) fn make_student(
    user_id: Uuid,
    nis: &str,
    name: &str,
    grade_id: Uuid,
) -> StudentLookupRef {
    StudentLookupRef {
        id: Uuid::new_v4(),
        user_id,
        nis: nis.to_owned(),
        nisn: format!("00{nis}"),
        full_name: Some(name.to_owned()),
        status: StudentStatusFilter::Active,
        grade_id: Some(grade_id),
        grade_name: None,
    }
}

pub(crate) fn build_identity_map(
    actor_id: Uuid,
    student_a: Uuid,
    student_b: Uuid,
    student_c: Uuid,
) -> Arc<dyn IdentityPort> {
    let staff_perms = [
        "finance-bills.read",
        "finance-bills.create",
        "finance-bills.void",
        "finance-payments.read",
        "finance-payments.create",
        "finance-payments.void",
        "finance-savings.read",
        "finance-savings.transact",
        "finance-savings.void",
    ];
    let both_own = ["finance-bills.read-own", "finance-savings.read-own"];
    Arc::new(MapIdentity::with_entries(vec![
        (
            "staff".to_owned(),
            identity_with_perms(actor_id, &staff_perms),
        ),
        ("no-perms".to_owned(), identity_with_perms(actor_id, &[])),
        (
            "student-a".to_owned(),
            identity_with_perms(student_a, &both_own),
        ),
        (
            "student-a-bills-only".to_owned(),
            identity_with_perms(student_a, &["finance-bills.read-own"]),
        ),
        (
            "student-a-savings-only".to_owned(),
            identity_with_perms(student_a, &["finance-savings.read-own"]),
        ),
        (
            "student-b".to_owned(),
            identity_with_perms(student_b, &both_own),
        ),
        (
            "student-c".to_owned(),
            identity_with_perms(student_c, &both_own),
        ),
    ]))
}

pub(crate) struct TestCtx {
    pub app: axum::Router,
    pub audit: Arc<RecordingAudit>,
    pub storage: Arc<MemoryStorage>,
    pub actor_id: Uuid,
    pub student_a: Uuid,
    pub student_b: Uuid,
    pub student_c: Uuid,
    pub grade_a: Uuid,
}

pub(crate) fn build_ctx(
    pool: PgPool,
    school_mode: FakeSchoolProfileMode,
    fail_students: bool,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let (actor_id, student_a, student_b, student_c) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let grade_a = Uuid::new_v4();
    let students = vec![
        make_student(student_a, "241001", "Ahmad Fauzi", grade_a),
        make_student(student_b, "241002", "Siti Rahma", Uuid::new_v4()),
        make_student(student_c, "241003", "Umar Faruq", Uuid::new_v4()),
    ];
    let audit = Arc::new(RecordingAudit::default());
    let storage = Arc::new(MemoryStorage::default());
    let http = ServiceClient::build_http_client()?;
    let svc = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let state = FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: build_identity_map(actor_id, student_a, student_b, student_c),
        audit_log: audit.clone(),
        storage: storage.clone(),
        academic_lookup: Arc::new(StubAcademicLookup),
        student_lookup: Arc::new(FakeStudentLookup {
            students,
            fail_reads: fail_students,
        }),
        identity_lookup: Arc::new(FakeIdentityLookup { mode: school_mode }),
        payroll_runs: Arc::new(HttpPayrollRuns::new(svc.clone(), "http://127.0.0.1:1")),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(svc.clone(), None)),
        admission_payments: Arc::new(HttpAdmissionPayments::new(svc, None)),
    };
    let app = build_router(state);
    Ok(TestCtx {
        app,
        audit,
        storage,
        actor_id,
        student_a,
        student_b,
        student_c,
        grade_a,
    })
}

pub(crate) fn default_school() -> FakeSchoolProfileMode {
    FakeSchoolProfileMode::Some(SchoolProfileRef {
        name: "MTs Persis 241 Test".to_owned(),
        email: Some("info@mts241.sch.id".to_owned()),
        phone: Some("022-123456".to_owned()),
        nsm: Some("121232040001".to_owned()),
        npsn: Some("20200001".to_owned()),
        address: Some("Jl. Raya Bandung".to_owned()),
    })
}

pub(crate) async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = if let Some(payload) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, val))
}

pub(crate) async fn send_multipart_proof(
    app: &axum::Router,
    uri: &str,
    token: &str,
    filename: &str,
    file_bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----FinanceTestBoundary7";
    let mut payload = Vec::new();
    payload.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    payload.extend_from_slice(file_bytes);
    payload.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::PUT)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(payload))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, val))
}

pub(crate) async fn fetch_seeded_cash_account_id(
    pool: &PgPool,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
            .fetch_one(pool)
            .await?,
    )
}

pub(crate) async fn fetch_fee_type_id(
    pool: &PgPool,
    code: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = $1")
            .bind(code)
            .fetch_one(pool)
            .await?,
    )
}

pub(crate) async fn issue_student_bill(
    app: &axum::Router,
    payer_user_id: Uuid,
    fee_type_id: Uuid,
    amount: i64,
    issue_date: &str,
    due_date: Option<&str>,
    period: Option<(i32, i32)>,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/finance-bills",
        Some("staff"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": payer_user_id,
            "feeTypeId": fee_type_id,
            "academicYearId": Uuid::new_v4(),
            "periodYear": period.map(|p| p.0),
            "periodMonth": period.map(|p| p.1),
            "issueDate": issue_date,
            "dueDate": due_date,
            "amount": amount,
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "issue bill failed: {body}");
    let bill_id: Uuid = body["data"]["id"].as_str().ok_or("bill id")?.parse()?;
    let item_id: Uuid = body["data"]["items"][0]["id"]
        .as_str()
        .ok_or("item id")?
        .parse()?;
    Ok((bill_id, item_id))
}

pub(crate) async fn post_single_payment(
    app: &axum::Router,
    payer_user_id: Uuid,
    cash_id: Uuid,
    date: &str,
    bill_id: Uuid,
    item_id: Uuid,
    amount: i64,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/finance-payments",
        Some("staff"),
        Some(json!({
            "payerUserId": payer_user_id,
            "paymentDate": date,
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": bill_id, "billItemId": item_id, "amount": amount }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "post payment failed: {body}");
    Ok(body["data"]["id"].as_str().ok_or("payment id")?.parse()?)
}

pub(crate) async fn post_savings_tx(
    app: &axum::Router,
    path: &str,
    user_id: Uuid,
    cash_id: Uuid,
    date: &str,
    amount: i64,
    is_opening: bool,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut payload = json!({
        "userId": user_id,
        "transactionDate": date,
        "cashAccountId": cash_id,
        "amount": amount,
    });
    if is_opening {
        payload["isOpeningBalance"] = json!(true);
    }
    send_json(app, Method::POST, path, Some("staff"), Some(payload)).await
}

pub(crate) async fn insert_cashier_deposit(
    pool: &PgPool,
    source_type: &str,
    source_col: &'static str,
    source_id: Uuid,
    amount: i64,
    status: &str,
    submitted_by_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let dep_id = Uuid::new_v4();
    let number = format!("STR-202612-{}", &dep_id.simple().to_string()[..4]);
    sqlx::query(
        "INSERT INTO cashier_deposits (id, deposit_number, deposit_date, submitted_by_id, total_amount, status) \
         VALUES ($1, $2, '2026-12-05', $3, $4, $5)",
    )
    .bind(dep_id)
    .bind(&number)
    .bind(submitted_by_id)
    .bind(amount)
    .bind(status)
    .execute(pool)
    .await?;
    let item_sql = format!(
        "INSERT INTO cashier_deposit_items (id, deposit_id, source_type, {source_col}, amount, is_active) \
         VALUES ($1, $2, $3, $4, $5, true)"
    );
    sqlx::query(sqlx::AssertSqlSafe(item_sql))
        .bind(Uuid::new_v4())
        .bind(dep_id)
        .bind(source_type)
        .bind(source_id)
        .bind(amount)
        .execute(pool)
        .await?;
    Ok(dep_id)
}
