use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use calamine::{Data, DataType, Reader, SheetVisible, Xlsx};
use employee_service::app::build_router;
use employee_service::platform::academic_lookup::HttpAcademicLookup;
use employee_service::platform::account_provisioning::HttpAccountProvisioning;
use employee_service::platform::presence_lookup::HttpPresenceLookup;
use employee_service::platform::profile_lookup::HttpProfileLookup;
use employee_service::shared::excel::parser::MAX_IMPORT_BYTES;
use employee_service::state::EmployeeState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::password::PasswordHasher;
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use rust_xlsxwriter::Workbook;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "prov-import-export";
const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

const TEMPLATE_HEADERS: [&str; 12] = [
    "Nama",
    "NIK",
    "NIP",
    "NUPTK",
    "Status Kepegawaian",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Username",
    "Password",
];

const EXPORT_HEADERS: [&str; 13] = [
    "Nama",
    "NIK",
    "NIP",
    "NUPTK",
    "Status Kepegawaian",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Jabatan",
    "Username",
    "Status",
];

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    make_app_with_bulk_timeout(pool, mock_uri, Duration::from_secs(60))
}

fn make_app_with_bulk_timeout(
    pool: PgPool,
    mock_uri: &str,
    bulk_request_timeout: Duration,
) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), PROV_TOKEN.to_owned(), Duration::from_secs(3));
    let state = EmployeeState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: PROV_TOKEN.to_owned(),
        bulk_request_timeout,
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
            http.clone(),
            mock_uri,
            PROV_TOKEN.to_owned(),
            Duration::from_secs(3),
        )),
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            http,
            mock_uri,
            PROV_TOKEN,
            Duration::from_secs(3),
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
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

const OPERATOR: &[&str] = &[
    "employees.read",
    "employees.read-personal",
    "employees.create",
    "employees.update",
];

async fn mount_identity(server: &MockServer, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": Uuid::new_v4().to_string(),
                "username": "employee-admin@mts241",
                "sessionId": "sess-import",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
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
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
) -> Result<(StatusCode, http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 8 * 1024 * 1024).await?.to_vec();
    Ok((status, headers, bytes))
}

fn build_multipart(boundary: &str, field_name: &str, file_name: &str, content: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(content.len() + 256);
    out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    out.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"{field_name}\"; filename=\"{file_name}\"\r\n"
        )
        .as_bytes(),
    );
    out.extend_from_slice(format!("Content-Type: {XLSX_MIME}\r\n\r\n").as_bytes());
    out.extend_from_slice(content);
    out.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    out
}

async fn post_multipart(
    app: &Router,
    uri: &str,
    bearer: &str,
    field_name: &str,
    file_name: &str,
    content: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----employee-import-boundary-241";
    let body = build_multipart(boundary, field_name, file_name, content);
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .header("content-length", body.len().to_string())
        .body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

fn build_xlsx(headers: &[&str], rows: &[Vec<&str>]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    for (col, title) in headers.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, *title)?;
    }
    for (r_idx, row) in rows.iter().enumerate() {
        let excel_row = u32::try_from(r_idx + 1)?;
        for (c_idx, val) in row.iter().enumerate() {
            sheet.write_string(excel_row, u16::try_from(c_idx)?, *val)?;
        }
    }
    Ok(wb.save_to_buffer()?)
}

fn cell_text(cell: &Data) -> String {
    cell.as_string().unwrap_or_default()
}

fn column_strings(range: &calamine::Range<Data>, col: usize) -> Vec<String> {
    range
        .rows()
        .filter_map(|row| row.get(col).and_then(DataType::as_string))
        .filter(|val| !val.is_empty())
        .collect()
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

async fn insert_primary_position(
    pool: &PgPool,
    emp_id: Uuid,
    pos_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary)
         VALUES ($1, $2, '2020-01-01', true)",
    )
    .bind(emp_id)
    .bind(pos_id)
    .execute(pool)
    .await?;
    Ok(())
}

fn sample_row_json(username: &str, nik: &str, et_code: &str) -> Value {
    json!({
        "username": username,
        "password": "Password123!",
        "name": format!("Pegawai {username}"),
        "nik": nik,
        "gender": "MALE",
        "birthPlace": "Garut",
        "birthDate": "1990-05-15",
        "email": format!("{username}@mts241.sch.id"),
        "phone": "+628123456789",
        "employmentTypeCode": et_code
    })
}

struct CountingFailResponder {
    hits: Arc<AtomicUsize>,
}

impl Respond for CountingFailResponder {
    fn respond(&self, _request: &WireRequest) -> ResponseTemplate {
        self.hits.fetch_add(1, Ordering::SeqCst);
        ResponseTemplate::new(500)
    }
}

struct CapturingProvisionResponder {
    bodies: Arc<Mutex<Vec<Value>>>,
}

impl Respond for CapturingProvisionResponder {
    fn respond(&self, request: &WireRequest) -> ResponseTemplate {
        if let Ok(parsed) = serde_json::from_slice::<Value>(&request.body)
            && let Ok(mut guard) = self.bodies.try_lock()
        {
            guard.push(parsed);
        }
        ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": Uuid::new_v4().to_string() }
        }))
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn export_returns_filtered_sorted_xlsx_with_13_columns(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (unauth_status, _, _) = send_raw(&app, Method::GET, "/employees/export", None).await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    mount_identity(&mock, &["employees.create"]).await;
    let (forbid_status, _, _) =
        send_raw(&app, Method::GET, "/employees/export", Some("tok")).await?;
    assert_eq!(forbid_status, StatusCode::FORBIDDEN);

    mock.reset().await;
    mount_identity(&mock, &["employees.read", "employees.read-personal"]).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    let gty_id = seeded_et_id(&pool, "GTY").await?;
    let teacher_pos = seeded_pos_id(&pool, "Guru").await?;
    let operator_pos = seeded_pos_id(&pool, "Operator").await?;

    let u_zaki = Uuid::new_v4();
    let u_budi = Uuid::new_v4();
    let u_citra = Uuid::new_v4();

    let e_zaki =
        insert_employee_row(&pool, u_zaki, Some("19800001"), Some("70001"), pns_id).await?;
    let e_budi = insert_employee_row(&pool, u_budi, Some("19800002"), None, pns_id).await?;
    let _e_citra = insert_employee_row(&pool, u_citra, None, Some("70003"), gty_id).await?;
    insert_primary_position(&pool, e_zaki, teacher_pos).await?;
    insert_primary_position(&pool, e_budi, operator_pos).await?;

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "userId": u_zaki.to_string(),
                    "username": "19800001",
                    "isActive": true,
                    "name": "Zaki Ahmad",
                    "nik": "3205010101800001",
                    "gender": "MALE",
                    "birthPlace": "Garut",
                    "birthDate": "1980-01-01",
                    "email": "zaki@mts241.sch.id",
                    "phone": "08111111111"
                },
                {
                    "userId": u_budi.to_string(),
                    "username": "19800002",
                    "isActive": false,
                    "name": "budi santoso",
                    "nik": "3205010101810002",
                    "gender": "MALE",
                    "birthPlace": "Bandung",
                    "birthDate": "1981-02-02",
                    "email": null,
                    "phone": null
                },
                {
                    "userId": u_citra.to_string(),
                    "username": "citra.gty",
                    "isActive": true,
                    "name": "Citra Dewi",
                    "nik": "3205010101820003",
                    "gender": "FEMALE",
                    "birthPlace": "Tasikmalaya",
                    "birthDate": "1982-03-03",
                    "email": "citra@mts241.sch.id",
                    "phone": "08222222222"
                }
            ]
        })))
        .mount(&mock)
        .await;

    let (status, headers, bytes) =
        send_raw(&app, Method::GET, "/employees/export", Some("tok")).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").and_then(|v| v.to_str().ok()),
        Some(XLSX_MIME)
    );
    assert_eq!(
        headers
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"employees.xlsx\"")
    );

    let mut wb = Xlsx::new(Cursor::new(bytes.as_slice()))?;
    assert_eq!(wb.sheet_names(), vec!["Employees"]);
    let range = wb.worksheet_range("Employees")?;
    let rows: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(cell_text).collect())
        .collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0], EXPORT_HEADERS);
    assert_eq!(rows[1][0], "budi santoso");
    assert_eq!(rows[1][10], "Operator");
    assert_eq!(rows[1][12], "Nonaktif");
    assert_eq!(rows[2][0], "Citra Dewi");
    assert_eq!(rows[2][5], "P");
    assert_eq!(rows[2][10], "");
    assert_eq!(rows[3][0], "Zaki Ahmad");
    assert_eq!(rows[3][4], "PNS");
    assert_eq!(rows[3][5], "L");
    assert_eq!(rows[3][10], "Guru");
    assert_eq!(rows[3][12], "Aktif");

    let filtered_uri = format!("/employees/export?employmentTypeId={pns_id}&isActive=true");
    let (st_f, _, bytes_f) = send_raw(&app, Method::GET, &filtered_uri, Some("tok")).await?;
    assert_eq!(st_f, StatusCode::OK);
    let mut wb_f = Xlsx::new(Cursor::new(bytes_f.as_slice()))?;
    let rows_f: Vec<Vec<String>> = wb_f
        .worksheet_range("Employees")?
        .rows()
        .map(|row| row.iter().map(cell_text).collect())
        .collect();
    assert_eq!(rows_f.len(), 2);
    assert_eq!(rows_f[1][0], "Zaki Ahmad");

    let (st_s, _, bytes_s) = send_raw(
        &app,
        Method::GET,
        "/employees/export?search=citra",
        Some("tok"),
    )
    .await?;
    assert_eq!(st_s, StatusCode::OK);
    let mut wb_s = Xlsx::new(Cursor::new(bytes_s.as_slice()))?;
    let rows_s: Vec<Vec<String>> = wb_s
        .worksheet_range("Employees")?
        .rows()
        .map(|row| row.iter().map(cell_text).collect())
        .collect();
    assert_eq!(rows_s.len(), 2);
    assert_eq!(rows_s[1][0], "Citra Dewi");

    let fresh_app = make_app(pool, &mock.uri())?;
    mock.reset().await;
    mount_identity(&mock, &["employees.read", "employees.read-personal"]).await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&mock)
        .await;
    let (st_503, _, _) =
        send_raw(&fresh_app, Method::GET, "/employees/export", Some("tok")).await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn import_template_returns_xlsx_with_visible_template_and_hidden_referensi(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;

    mount_identity(&mock, &["employees.create"]).await;
    let (forbid, _, _) =
        send_raw(&app, Method::GET, "/employees/import-template", Some("tok")).await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    mock.reset().await;
    mount_identity(&mock, &["employees.read", "employees.read-personal"]).await;

    sqlx::query("INSERT INTO employment_types (code, name) VALUES ('HONORER', 'Honorer')")
        .execute(&pool)
        .await?;
    sqlx::query(
        "INSERT INTO employment_types (code, name, deleted_at)
         VALUES ('ARCHIVED', 'Archived', now())",
    )
    .execute(&pool)
    .await?;

    let (status, headers, bytes) =
        send_raw(&app, Method::GET, "/employees/import-template", Some("tok")).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").and_then(|v| v.to_str().ok()),
        Some(XLSX_MIME)
    );
    assert_eq!(
        headers
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"employee_import_template.xlsx\"")
    );

    let mut wb = Xlsx::new(Cursor::new(bytes.as_slice()))?;
    assert_eq!(
        wb.sheet_names(),
        vec!["Template Import Pegawai", "Referensi"]
    );
    let meta = wb.sheets_metadata();
    assert_eq!(meta[0].visible, SheetVisible::Visible);
    assert_eq!(meta[1].visible, SheetVisible::Hidden);

    let sheet0 = wb.worksheet_range("Template Import Pegawai")?;
    let header_row: Vec<String> = sheet0
        .rows()
        .next()
        .ok_or("missing template header")?
        .iter()
        .map(cell_text)
        .collect();
    assert_eq!(header_row, TEMPLATE_HEADERS);

    let ref_sheet = wb.worksheet_range("Referensi")?;
    assert_eq!(
        column_strings(&ref_sheet, 0),
        vec!["GTT", "GTY", "HONORER", "PNS", "PPPK", "PTT", "PTY"]
    );
    assert_eq!(column_strings(&ref_sheet, 1), vec!["L", "P"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_is_strictly_read_only_and_rejects_unknown_or_blank_employment_type(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;

    mount_identity(&mock, &["employees.read", "employees.read-personal"]).await;
    let valid_xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[vec![
            "Ahmad",
            "3205010101900001",
            "",
            "",
            "PNS",
            "L",
            "Garut",
            "1990-01-01",
            "ahmad@mts241.sch.id",
            "08123456789",
            "ahmad.ok",
            "Password123!",
        ]],
    )?;
    let (forbid, _) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "emp.xlsx",
        &valid_xlsx,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    mock.reset().await;
    mount_identity(&mock, &["employees.create"]).await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;

    let et_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM employment_types")
        .fetch_one(&pool)
        .await?;
    assert_eq!(et_before, 6);

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[
            vec![
                "Pegawai Unknown",
                "3205010101900011",
                "",
                "",
                "UNKNOWN_X",
                "L",
                "Garut",
                "1990-01-01",
                "u1@mts241.sch.id",
                "08123456789",
                "emp.unknown",
                "Password123!",
            ],
            vec![
                "Pegawai Blank",
                "3205010101900012",
                "",
                "",
                "",
                "P",
                "Bandung",
                "1991-02-02",
                "u2@mts241.sch.id",
                "08123456788",
                "emp.blank",
                "Password123!",
            ],
            vec![
                "Pegawai Valid",
                "3205010101900013",
                "",
                "",
                "PNS",
                "L",
                "Garut",
                "1992-03-03",
                "u3@mts241.sch.id",
                "+628123456787",
                "emp.valid",
                "Password123!",
            ],
        ],
    )?;

    let (status, body) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "preview.xlsx",
        &xlsx,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);

    let data = &body["data"];
    assert_eq!(data["total"], 3);
    assert_eq!(data["success"], 1);
    assert_eq!(data["failed"], 2);
    assert_eq!(data["conflict"], 0);

    let results = data["results"].as_array().ok_or("results array")?;
    assert_eq!(results[0]["row"], 2);
    assert_eq!(results[0]["status"], "FAILED");
    assert_eq!(
        results[0]["issues"][0]["code"],
        "EMPLOYMENT_TYPE_CODE_NOT_FOUND"
    );
    assert_eq!(results[0]["issues"][0]["data"]["code"], "UNKNOWN_X");

    assert_eq!(results[1]["row"], 3);
    assert_eq!(results[1]["status"], "FAILED");
    assert_eq!(results[1]["issues"][0]["code"], "FIELD_REQUIRED");
    assert_eq!(
        results[1]["issues"][0]["data"]["field"],
        "employmentTypeCode"
    );

    assert_eq!(results[2]["row"], 4);
    assert_eq!(results[2]["status"], "SUCCESS");
    assert_eq!(results[2]["username"], "emp.valid");

    let et_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM employment_types")
        .fetch_one(&pool)
        .await?;
    let emp_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM employees")
        .fetch_one(&pool)
        .await?;
    assert_eq!(et_after, 6);
    assert_eq!(emp_after, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_detects_in_file_duplicates_db_conflicts_and_identity_failures(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;
    mount_identity(&mock, &["employees.create"]).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    let emp_nip =
        insert_employee_row(&pool, Uuid::new_v4(), Some("19800001"), None, pns_id).await?;
    let emp_nuptk =
        insert_employee_row(&pool, Uuid::new_v4(), None, Some("77770001"), pns_id).await?;
    let nik_emp_user = Uuid::new_v4();
    let emp_nik = insert_employee_row(&pool, nik_emp_user, None, None, pns_id).await?;
    let unrelated_user = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3578000000000003"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": nik_emp_user.to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("username", "taken.user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": true, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3578000000000099"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": unrelated_user.to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[
            vec![
                "Fresh One",
                "3578000000000010",
                "19900001",
                "88880001",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "fresh.one",
                "Password123!",
            ],
            vec![
                "Dup Username",
                "3578000000000011",
                "19900002",
                "88880002",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "fresh.one",
                "Password123!",
            ],
            vec![
                "Dup File NIP",
                "3578000000000012",
                "19900001",
                "",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "dup.nip",
                "Password123!",
            ],
            vec![
                "Dup File NUPTK",
                "3578000000000013",
                "",
                "88880001",
                "PNS",
                "P",
                "Garut",
                "1990-01-01",
                "",
                "",
                "dup.nuptk",
                "Password123!",
            ],
            vec![
                "Dup File NIK",
                "3578000000000010",
                "",
                "",
                "PNS",
                "P",
                "Garut",
                "1990-01-01",
                "",
                "",
                "dup.nik",
                "Password123!",
            ],
            vec![
                "DB NIP Conflict",
                "3578000000000014",
                "19800001",
                "",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "db.nip",
                "Password123!",
            ],
            vec![
                "DB NUPTK Conflict",
                "3578000000000015",
                "",
                "77770001",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "db.nuptk",
                "Password123!",
            ],
            vec![
                "DB NIK Conflict",
                "3578000000000003",
                "",
                "",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "db.nik",
                "Password123!",
            ],
            vec![
                "Taken Username",
                "3578000000000016",
                "",
                "",
                "PNS",
                "L",
                "Garut",
                "1990-01-01",
                "",
                "",
                "taken.user",
                "Password123!",
            ],
            vec![
                "Unrelated NIK",
                "3578000000000099",
                "",
                "",
                "PNS",
                "P",
                "Garut",
                "1990-01-01",
                "",
                "",
                "unrelated.nik",
                "Password123!",
            ],
        ],
    )?;

    let (status, body) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "mixed.xlsx",
        &xlsx,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);

    let data = &body["data"];
    assert_eq!(data["total"], 10);
    assert_eq!(data["success"], 1);
    assert_eq!(data["failed"], 3);
    assert_eq!(data["conflict"], 6);

    let results = data["results"].as_array().ok_or("results array")?;
    assert_eq!(results[0]["row"], 2);
    assert_eq!(results[0]["status"], "SUCCESS");

    assert_eq!(results[1]["row"], 3);
    assert_eq!(results[1]["status"], "FAILED");

    assert_eq!(results[2]["row"], 4);
    assert_eq!(results[2]["status"], "CONFLICT");
    assert!(results[2]["existingId"].is_null());

    assert_eq!(results[3]["row"], 5);
    assert_eq!(results[3]["status"], "CONFLICT");

    assert_eq!(results[4]["row"], 6);
    assert_eq!(results[4]["status"], "CONFLICT");

    assert_eq!(results[5]["row"], 7);
    assert_eq!(results[5]["status"], "CONFLICT");
    assert_eq!(results[5]["existingId"], emp_nip.to_string());

    assert_eq!(results[6]["row"], 8);
    assert_eq!(results[6]["status"], "CONFLICT");
    assert_eq!(results[6]["existingId"], emp_nuptk.to_string());

    assert_eq!(results[7]["row"], 9);
    assert_eq!(results[7]["status"], "CONFLICT");
    assert_eq!(results[7]["existingId"], emp_nik.to_string());

    assert_eq!(results[8]["row"], 10);
    assert_eq!(results[8]["status"], "FAILED");

    assert_eq!(results[9]["row"], 11);
    assert_eq!(results[9]["status"], "FAILED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_rejects_bad_uploads_and_fails_closed_503(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    mount_identity(&mock, &["employees.create"]).await;

    let (st_missing, _) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "wrong_field",
        "a.xlsx",
        b"data",
    )
    .await?;
    assert_eq!(st_missing, StatusCode::BAD_REQUEST);

    let (st_empty, _) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "empty.xlsx",
        b"",
    )
    .await?;
    assert_eq!(st_empty, StatusCode::BAD_REQUEST);

    let (st_non_zip, _) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "fake.xlsx",
        b"not a zip file",
    )
    .await?;
    assert_eq!(st_non_zip, StatusCode::BAD_REQUEST);

    let mut oversized = vec![0_u8; MAX_IMPORT_BYTES + 1024];
    oversized[..4].copy_from_slice(b"PK\x03\x04");
    let (st_big, body_big) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "big.xlsx",
        &oversized,
    )
    .await?;
    assert_eq!(st_big, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body_big["code"], "FILE_TOO_LARGE");

    let too_many_rows: Vec<Vec<&str>> = (0..1001)
        .map(|_| vec!["Pegawai", "3205010101900001", "PNS"])
        .collect();
    let too_many_xlsx = build_xlsx(&["Nama", "NIK", "Status Kepegawaian"], &too_many_rows)?;
    let (st_rows, body_rows) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "many.xlsx",
        &too_many_xlsx,
    )
    .await?;
    assert_eq!(st_rows, StatusCode::BAD_REQUEST);
    assert_eq!(body_rows["code"], "TOO_MANY_ROWS");

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&mock)
        .await;
    let one_row_xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[vec![
            "Ahmad",
            "3205010101900001",
            "",
            "",
            "PNS",
            "L",
            "Garut",
            "1990-01-01",
            "",
            "",
            "ahmad.503",
            "Password123!",
        ]],
    )?;
    let (st_503, _) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "valid.xlsx",
        &one_row_xlsx,
    )
    .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_requires_both_permissions_and_validates_request_upfront(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    let valid_payload = json!({
        "conflicts": [{
            "action": "skip",
            "data": sample_row_json("user001", "3205010101900001", "PNS")
        }]
    });

    mount_identity(&mock, &["employees.create"]).await;
    let (st_create_only, _) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(valid_payload.clone()),
    )
    .await?;
    assert_eq!(st_create_only, StatusCode::FORBIDDEN);

    mock.reset().await;
    mount_identity(&mock, &["employees.update"]).await;
    let (st_update_only, _) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(valid_payload),
    )
    .await?;
    assert_eq!(st_update_only, StatusCode::FORBIDDEN);

    mock.reset().await;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;

    let too_many: Vec<Value> = (0..1001)
        .map(|i| {
            json!({
                "action": "skip",
                "data": sample_row_json(&format!("emp{i}"), "3205010101900001", "PNS")
            })
        })
        .collect();
    let (st_1001, _) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(json!({ "conflicts": too_many })),
    )
    .await?;
    assert_eq!(st_1001, StatusCode::BAD_REQUEST);

    let invalid_cases = vec![
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ok1", "password": "Password123!", "name": "A", "nik": "123",
            "gender": "OTHER", "birthPlace": "Garut", "birthDate": "1990-01-01",
            "employmentTypeCode": "PNS"
        }}]}),
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ok1", "password": "Password123!", "name": "A", "nik": "123",
            "gender": "MALE", "birthPlace": "Garut", "birthDate": "2025-02-30",
            "employmentTypeCode": "PNS"
        }}]}),
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ok1", "password": "short", "name": "A", "nik": "123",
            "gender": "MALE", "birthPlace": "Garut", "birthDate": "1990-01-01",
            "employmentTypeCode": "PNS"
        }}]}),
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ok1", "password": "Password123!", "name": "A", "nik": "123",
            "gender": "MALE", "birthPlace": "Garut", "birthDate": "1990-01-01",
            "email": "invalid-email", "employmentTypeCode": "PNS"
        }}]}),
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ok1", "password": "Password123!", "name": "A", "nik": "123",
            "gender": "MALE", "birthPlace": "Garut", "birthDate": "1990-01-01",
            "phone": "0812-abc", "employmentTypeCode": "PNS"
        }}]}),
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ab", "password": "Password123!", "name": "A", "nik": "123",
            "gender": "MALE", "birthPlace": "Garut", "birthDate": "1990-01-01",
            "employmentTypeCode": "PNS"
        }}]}),
        json!({ "conflicts": [{ "action": "update", "data": {
            "username": "ok1", "password": "Password123!", "name": "A", "nik": "123",
            "gender": "MALE", "birthPlace": "Garut", "birthDate": "1990-01-01",
            "employmentTypeCode": ""
        }}]}),
    ];

    for payload in invalid_cases {
        let (st, _) = send_json(
            &app,
            Method::POST,
            "/employees/bulk-import/resolve",
            Some("tok"),
            Some(payload),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let unknown_action = json!({ "conflicts": [{ "action": "delete", "data": sample_row_json("ok1", "123", "PNS") }]});
    let uri = "/employees/bulk-import/resolve";
    let (st, body) = send_json(&app, Method::POST, uri, Some("tok"), Some(unknown_action)).await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "INVALID_BODY");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_handles_skip_create_unknown_et_and_update_with_cache_invalidation(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;
    mount_identity(&mock, OPERATOR).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    let pppk_id = seeded_et_id(&pool, "PPPK").await?;
    let gty_id = seeded_et_id(&pool, "GTY").await?;

    let existing_user = Uuid::new_v4();
    let existing_emp =
        insert_employee_row(&pool, existing_user, Some("19850001"), None, pns_id).await?;

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": existing_user.to_string(),
                "username": "19850001",
                "isActive": true,
                "name": "Nama Lama",
                "nik": "3205010101850001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1985-01-01",
                "email": "lama@mts241.sch.id",
                "phone": "0811111111"
            }]
        })))
        .mount(&mock)
        .await;

    let (warm_st, warm_body) = send_json(
        &app,
        Method::GET,
        &format!("/employees/{existing_emp}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(warm_st, StatusCode::OK);
    assert_eq!(warm_body["data"]["user"]["profile"]["name"], "Nama Lama");

    let captured_provisions = Arc::new(Mutex::new(Vec::<Value>::new()));
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(CapturingProvisionResponder {
            bodies: Arc::clone(&captured_provisions),
        })
        .mount(&mock)
        .await;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3205010101850001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": existing_user.to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;

    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{existing_user}/profile")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": Uuid::new_v4().to_string(),
                "userId": existing_user.to_string(),
                "name": "Nama Baru",
                "nik": "3205010101850001",
                "gender": "MALE",
                "birthPlace": "Bandung",
                "birthDate": "1985-01-01",
                "email": "baru@mts241.sch.id",
                "phone": "+628123456789"
            }
        })))
        .mount(&mock)
        .await;

    let resolve_payload = json!({
        "conflicts": [
            {
                "existingId": existing_emp.to_string(),
                "action": "skip",
                "data": sample_row_json("skip.row", "3205010101900001", "PNS")
            },
            {
                "action": "update",
                "data": {
                    "username": "new.gty.emp",
                    "password": "MySecretPass1!",
                    "name": "Pegawai Baru GTY",
                    "nik": "3205010101900002",
                    "gender": "FEMALE",
                    "birthPlace": "Garut",
                    "birthDate": "1993-06-20",
                    "email": "new.gty@mts241.sch.id",
                    "phone": "+628123456780",
                    "nip": "19930001",
                    "employmentTypeCode": "GTY"
                }
            },
            {
                "action": "update",
                "data": sample_row_json("bad.et.emp", "3205010101900003", "UNKNOWN_Z")
            },
            {
                "existingId": existing_emp.to_string(),
                "action": "update",
                "data": {
                    "username": "19850001",
                    "password": "IgnoredPassword1!",
                    "name": "Nama Baru",
                    "nik": "3205010101850001",
                    "gender": "MALE",
                    "birthPlace": "Bandung",
                    "birthDate": "1985-01-01",
                    "email": "baru@mts241.sch.id",
                    "phone": "+628123456789",
                    "nip": "19850001",
                    "employmentTypeCode": "PPPK"
                }
            }
        ]
    });

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(resolve_payload),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);

    let data = &body["data"];
    assert_eq!(data["total"], 4);
    assert_eq!(data["updated"], 2);
    assert_eq!(data["skipped"], 1);
    assert_eq!(data["failed"], 1);

    let errors = data["errors"].as_array().ok_or("errors array")?;
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["existingId"], "NEW_ROW");
    assert_eq!(errors[0]["error"]["code"], "EMPLOYMENT_TYPE_CODE_NOT_FOUND");
    assert_eq!(errors[0]["error"]["data"]["code"], "UNKNOWN_Z");

    let et_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM employment_types")
        .fetch_one(&pool)
        .await?;
    assert_eq!(et_count, 6);

    let created_et: Uuid =
        sqlx::query_scalar("SELECT employment_type_id FROM employees WHERE nip = '19930001'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(created_et, gty_id);

    let updated_et: Uuid =
        sqlx::query_scalar("SELECT employment_type_id FROM employees WHERE id = $1")
            .bind(existing_emp)
            .fetch_one(&pool)
            .await?;
    assert_eq!(updated_et, pppk_id);

    let provisions = captured_provisions.lock().await;
    assert_eq!(provisions.len(), 1);
    assert_eq!(provisions[0]["roleCode"], "EMPLOYEE");
    assert_eq!(provisions[0]["username"], "new.gty.emp");
    let phc = provisions[0]["passwordHash"]
        .as_str()
        .ok_or("passwordHash")?;
    assert!(phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    let parsed_hash = PasswordHash::new(phc).map_err(|err| err.to_string())?;
    Argon2::default()
        .verify_password(b"MySecretPass1!", &parsed_hash)
        .map_err(|err| err.to_string())?;
    drop(provisions);

    mock.reset().await;
    mount_identity(&mock, &["employees.read", "employees.read-personal"]).await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": existing_user.to_string(),
                "username": "19850001",
                "isActive": true,
                "name": "Nama Baru",
                "nik": "3205010101850001",
                "gender": "MALE",
                "birthPlace": "Bandung",
                "birthDate": "1985-01-01",
                "email": "baru@mts241.sch.id",
                "phone": "+628123456789"
            }]
        })))
        .mount(&mock)
        .await;

    let (after_st, after_body) = send_json(
        &app,
        Method::GET,
        &format!("/employees/{existing_emp}"),
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(after_st, StatusCode::OK);
    assert_eq!(after_body["data"]["user"]["profile"]["name"], "Nama Baru");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_aborts_immediately_with_503_when_identity_fails(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;

    let lookup_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(CountingFailResponder {
            hits: Arc::clone(&lookup_hits),
        })
        .mount(&mock)
        .await;

    let payload = json!({
        "conflicts": [
            { "action": "update", "data": sample_row_json("row1", "3205010101900101", "PNS") },
            { "action": "update", "data": sample_row_json("row2", "3205010101900102", "PNS") },
            { "action": "update", "data": sample_row_json("row3", "3205010101900103", "PNS") }
        ]
    });

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(payload.clone()),
    )
    .await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(lookup_hits.load(Ordering::SeqCst), 1);

    mock.reset().await;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    let provision_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(CountingFailResponder {
            hits: Arc::clone(&provision_hits),
        })
        .mount(&mock)
        .await;

    let (status_prov, _) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(payload),
    )
    .await?;
    assert_eq!(status_prov, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(provision_hits.load(Ordering::SeqCst), 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_resolves_fallback_id_continues_after_4xx_and_roundtrips_preview(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    let gty_id = seeded_et_id(&pool, "GTY").await?;
    let existing_user = Uuid::new_v4();
    let existing_emp =
        insert_employee_row(&pool, existing_user, Some("19880001"), None, pns_id).await?;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": existing_user.to_string(),
                "username": "19880001",
                "isActive": true,
                "name": "Existing Fallback",
                "nik": "3205010101880001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1988-01-01",
                "email": null,
                "phone": null
            }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{existing_user}/profile")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": Uuid::new_v4().to_string(),
                "userId": existing_user.to_string(),
                "name": "Updated Via Fallback",
                "nik": "3205010101880001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1988-01-01",
                "email": null,
                "phone": null
            }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": Uuid::new_v4().to_string() }
        })))
        .mount(&mock)
        .await;

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[vec![
            "Roundtrip Row",
            "3205010101950001",
            "19950001",
            "",
            "pns",
            "P",
            "Garut",
            "1995-07-07",
            "rt@mts241.sch.id",
            "081234567890",
            "roundtrip.emp",
            "Password123!",
        ]],
    )?;
    let (st_prev, prev_body) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "roundtrip.xlsx",
        &xlsx,
    )
    .await?;
    assert_eq!(st_prev, StatusCode::CREATED);
    assert_eq!(prev_body["data"]["success"], 1);
    let echoed_data = prev_body["data"]["results"][0]["data"].clone();

    let missing_id = Uuid::new_v4();
    let resolve_payload = json!({
        "conflicts": [
            {
                "existingId": missing_id.to_string(),
                "action": "update",
                "data": sample_row_json("missing.target", "3205010101900090", "PNS")
            },
            {
                "action": "update",
                "data": {
                    "username": "19880001",
                    "password": "Password123!",
                    "name": "Updated Via Fallback",
                    "nik": "3205010101880001",
                    "gender": "MALE",
                    "birthPlace": "Garut",
                    "birthDate": "1988-01-01",
                    "nip": "19880001",
                    "employmentTypeCode": "gty"
                }
            },
            {
                "action": "update",
                "data": echoed_data
            }
        ]
    });

    let (st_res, res_body) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(resolve_payload),
    )
    .await?;
    assert_eq!(st_res, StatusCode::CREATED);
    assert_eq!(res_body["data"]["total"], 3);
    assert_eq!(res_body["data"]["updated"], 2);
    assert_eq!(res_body["data"]["failed"], 1);
    assert_eq!(
        res_body["data"]["errors"][0]["existingId"],
        missing_id.to_string()
    );

    let updated_et: Uuid =
        sqlx::query_scalar("SELECT employment_type_id FROM employees WHERE id = $1")
            .bind(existing_emp)
            .fetch_one(&pool)
            .await?;
    assert_eq!(updated_et, gty_id);
    let rt_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM employees WHERE nip = '19950001')")
            .fetch_one(&pool)
            .await?;
    assert!(rt_exists);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_router_applies_bulk_timeout_and_body_limits_independently(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app_with_bulk_timeout(pool.clone(), &mock.uri(), Duration::from_millis(100))?;
    mount_identity(&mock, OPERATOR).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    insert_employee_row(&pool, Uuid::new_v4(), Some("19890001"), None, pns_id).await?;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(300))
                .set_body_json(json!({ "data": [] })),
        )
        .mount(&mock)
        .await;

    let (st_timeout, _, _) = send_raw(&app, Method::GET, "/employees/export", Some("tok")).await?;
    assert_eq!(st_timeout, StatusCode::REQUEST_TIMEOUT);

    let app_normal = make_app(pool, &mock.uri())?;
    let mut over_6_mib = vec![0_u8; 6 * 1024 * 1024 + 1024];
    over_6_mib[..4].copy_from_slice(b"PK\x03\x04");
    let (st_413, _) = post_multipart(
        &app_normal,
        "/employees/bulk-import",
        "tok",
        "file",
        "huge.xlsx",
        &over_6_mib,
    )
    .await?;
    assert_eq!(st_413, StatusCode::PAYLOAD_TOO_LARGE);

    let padding = "A".repeat(94);
    let many_items: Vec<Value> = (0..1000)
        .map(|i| {
            json!({
                "existingId": Uuid::new_v4().to_string(),
                "action": "skip",
                "data": {
                    "username": format!("emp_{i:04}_{}", "x".repeat(40)),
                    "password": format!("Password123!_{}", "🐎".repeat(80)),
                    "name": format!("{padding}_{i:04}"),
                    "nik": format!("320501010190{i:04}"),
                    "gender": "MALE",
                    "birthPlace": format!("{padding}_{i:04}"),
                    "birthDate": "1990-01-01",
                    "email": format!("user_{i:04}_{}@mts241.sch.id", "e".repeat(230)),
                    "phone": "+628123456789",
                    "nip": format!("199001010000{i:04}"),
                    "nuptk": format!("777701010000{i:04}"),
                    "employmentTypeCode": "PNS"
                }
            })
        })
        .collect();
    let big_resolve_payload = json!({ "conflicts": many_items });
    let encoded_len = serde_json::to_vec(&big_resolve_payload)?.len();
    assert!(encoded_len > 1024 * 1024);
    assert!(encoded_len < 2 * 1024 * 1024);

    let (st_large_resolve, body_large_resolve) = send_json(
        &app_normal,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(big_resolve_payload),
    )
    .await?;
    assert_eq!(st_large_resolve, StatusCode::CREATED);
    assert_eq!(body_large_resolve["data"]["skipped"], 1000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_rejects_short_username_under_3_chars(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    mount_identity(&mock, &["employees.create"]).await;

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[vec![
            "Short Id",
            "3205010101900021",
            "",
            "",
            "PNS",
            "L",
            "Garut",
            "1990-01-01",
            "",
            "",
            "ab",
            "Password123!",
        ]],
    )?;

    let (status, body) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "short_id.xlsx",
        &xlsx,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["failed"], 1);
    assert_eq!(body["data"]["success"], 0);
    assert_eq!(body["data"]["results"][0]["status"], "FAILED");
    assert_eq!(
        body["data"]["results"][0]["issues"][0]["data"]["field"],
        "username"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_fails_unknown_employment_type_even_when_nip_collides_without_upstream_lookup(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;
    mount_identity(&mock, &["employees.create"]).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    insert_employee_row(&pool, Uuid::new_v4(), Some("19809999"), None, pns_id).await?;

    let lookup_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(CountingFailResponder {
            hits: Arc::clone(&lookup_hits),
        })
        .mount(&mock)
        .await;

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[vec![
            "Collide Unknown ET",
            "3205010101900022",
            "19809999",
            "",
            "UNKNOWN_X",
            "L",
            "Garut",
            "1990-01-01",
            "",
            "",
            "collide.unknown",
            "Password123!",
        ]],
    )?;

    let (status, body) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "unknown_collide.xlsx",
        &xlsx,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["failed"], 1);
    assert_eq!(body["data"]["conflict"], 0);
    assert_eq!(body["data"]["results"][0]["status"], "FAILED");
    assert_eq!(
        body["data"]["results"][0]["issues"][0]["data"]["code"],
        "UNKNOWN_X"
    );
    assert_eq!(lookup_hits.load(Ordering::SeqCst), 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_invalid_or_failed_rows_do_not_poison_duplicate_detection(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    mount_identity(&mock, &["employees.create"]).await;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[
            vec![
                "Invalid Date Row",
                "3205010101910001",
                "19910001",
                "",
                "PNS",
                "L",
                "Garut",
                "2025-02-30",
                "",
                "",
                "clean.emp",
                "Password123!",
            ],
            vec![
                "Unknown ET Row",
                "3205010101910001",
                "19910001",
                "",
                "NO_SUCH_ET",
                "L",
                "Garut",
                "1991-01-01",
                "",
                "",
                "clean.emp",
                "Password123!",
            ],
            vec![
                "Valid Claiming Row",
                "3205010101910001",
                "19910001",
                "",
                "PNS",
                "L",
                "Garut",
                "1991-01-01",
                "",
                "",
                "clean.emp",
                "Password123!",
            ],
            vec![
                "Dup Username Failed Row",
                "3205010101910002",
                "19910002",
                "",
                "PNS",
                "L",
                "Garut",
                "1991-01-02",
                "",
                "",
                "clean.emp",
                "Password123!",
            ],
            vec![
                "Valid After Dup Username",
                "3205010101910002",
                "19910002",
                "",
                "PNS",
                "P",
                "Garut",
                "1991-01-02",
                "",
                "",
                "other.emp",
                "Password123!",
            ],
        ],
    )?;

    let (status, body) = post_multipart(
        &app,
        "/employees/bulk-import",
        "tok",
        "file",
        "no_poison.xlsx",
        &xlsx,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["total"], 5);
    assert_eq!(body["data"]["failed"], 3);
    assert_eq!(body["data"]["conflict"], 0);
    assert_eq!(body["data"]["success"], 2);
    let results = body["data"]["results"].as_array().ok_or("results array")?;
    assert_eq!(results[0]["status"], "FAILED");
    assert_eq!(results[1]["status"], "FAILED");
    assert_eq!(results[2]["status"], "SUCCESS");
    assert_eq!(results[3]["status"], "FAILED");
    assert_eq!(results[4]["status"], "SUCCESS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_nik_conflict_leaves_local_db_unchanged_and_skips_profile_batch(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;

    let pns_id = seeded_et_id(&pool, "PNS").await?;
    let gty_id = seeded_et_id(&pool, "GTY").await?;
    let emp_user = Uuid::new_v4();
    let other_user = Uuid::new_v4();
    let emp_id = insert_employee_row(&pool, emp_user, Some("19860001"), None, pns_id).await?;

    let batch_hits = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(CountingFailResponder {
            hits: Arc::clone(&batch_hits),
        })
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3205010101999999"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": other_user.to_string() }
        })))
        .mount(&mock)
        .await;

    let conflict_payload = json!({
        "conflicts": [{
            "existingId": emp_id.to_string(),
            "action": "update",
            "data": {
                "username": "19860001",
                "password": "Password123!",
                "name": "Should Not Mutate",
                "nik": "3205010101999999",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1986-01-01",
                "nip": "19869999",
                "employmentTypeCode": "GTY"
            }
        }]
    });

    let (st_conflict, body_conflict) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(conflict_payload),
    )
    .await?;
    assert_eq!(st_conflict, StatusCode::CREATED);
    assert_eq!(body_conflict["data"]["updated"], 0);
    assert_eq!(body_conflict["data"]["failed"], 1);
    assert_eq!(
        body_conflict["data"]["errors"][0]["existingId"],
        emp_id.to_string()
    );

    let (db_nip, db_et): (Option<String>, Uuid) =
        sqlx::query_as("SELECT nip, employment_type_id FROM employees WHERE id = $1")
            .bind(emp_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(db_nip.as_deref(), Some("19860001"));
    assert_eq!(db_et, pns_id);
    assert_eq!(batch_hits.load(Ordering::SeqCst), 0);

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3205010101860001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": emp_user.to_string() }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{emp_user}/profile")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": Uuid::new_v4().to_string(),
                "userId": emp_user.to_string(),
                "name": "Updated Cleanly",
                "nik": "3205010101860001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1986-01-01",
                "email": null,
                "phone": null
            }
        })))
        .mount(&mock)
        .await;

    let ok_payload = json!({
        "conflicts": [{
            "existingId": emp_id.to_string(),
            "action": "update",
            "data": {
                "username": "19860001",
                "password": "Password123!",
                "name": "Updated Cleanly",
                "nik": "3205010101860001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1986-01-01",
                "nip": "19860002",
                "employmentTypeCode": "GTY"
            }
        }]
    });

    let (st_ok, body_ok) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(ok_payload),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(body_ok["data"]["updated"], 1);
    assert_eq!(body_ok["data"]["failed"], 0);

    let (db_nip_after, db_et_after): (Option<String>, Uuid) =
        sqlx::query_as("SELECT nip, employment_type_id FROM employees WHERE id = $1")
            .bind(emp_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(db_nip_after.as_deref(), Some("19860002"));
    assert_eq!(db_et_after, gty_id);
    assert_eq!(batch_hits.load(Ordering::SeqCst), 0);
    Ok(())
}

async fn send_chunked_resolve(
    addr: std::net::SocketAddr,
    payload: Vec<u8>,
) -> Result<(String, Value), Box<dyn std::error::Error>> {
    use std::io::{Read, Write};

    let raw = tokio::task::spawn_blocking(move || -> std::io::Result<String> {
        let mut stream = std::net::TcpStream::connect(addr)?;
        let header = "POST /employees/bulk-import/resolve HTTP/1.1\r\n\
            Host: 127.0.0.1\r\n\
            Authorization: Bearer tok\r\n\
            Content-Type: application/json\r\n\
            Transfer-Encoding: chunked\r\n\
            Connection: close\r\n\r\n";
        stream.write_all(header.as_bytes())?;
        let mut write_failed = false;
        for chunk in payload.chunks(64 * 1024) {
            let prefix = format!("{:x}\r\n", chunk.len());
            if stream.write_all(prefix.as_bytes()).is_err()
                || stream.write_all(chunk).is_err()
                || stream.write_all(b"\r\n").is_err()
            {
                write_failed = true;
                break;
            }
        }
        if !write_failed {
            let _ = stream.write_all(b"0\r\n\r\n");
        }
        let mut response = String::new();
        let _ = stream.read_to_string(&mut response);
        Ok(response)
    })
    .await??;
    let status_line = raw.lines().next().unwrap_or_default().to_owned();
    let body_str = raw.split_once("\r\n\r\n").map_or("", |(_, b)| b);
    let parsed: Value = serde_json::from_str(body_str).unwrap_or(Value::Null);
    Ok((status_line, parsed))
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_returns_413_for_oversized_fixed_and_chunked_bodies(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;

    let oversized = format!(
        "{{\"conflicts\":[{{\"action\":\"skip\",\"data\":{{\"name\":\"{}\"}}}}]}}",
        "x".repeat(2 * 1024 * 1024 + 4096)
    )
    .into_bytes();

    let fixed_req = Request::builder()
        .method(Method::POST)
        .uri("/employees/bulk-import/resolve")
        .header("authorization", "Bearer tok")
        .header("content-type", "application/json")
        .body(Body::from(oversized.clone()))?;
    let fixed_resp = app.clone().oneshot(fixed_req).await?;
    assert_eq!(fixed_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server_task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let (status_line, body) = send_chunked_resolve(addr, oversized).await?;
    server_task.abort();

    assert!(
        status_line.starts_with("HTTP/1.1 413"),
        "expected 413 for chunked body, got: {status_line} body={body}"
    );
    assert_eq!(body["statusCode"], 413);
    assert_eq!(body["code"], "PAYLOAD_TOO_LARGE");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resolve_bulk_import_new_row_issues_single_account_lookup(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool.clone(), &mock.uri())?;
    mount_identity(&mock, &["employees.create", "employees.update"]).await;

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
            "data": { "id": Uuid::new_v4().to_string() }
        })))
        .mount(&mock)
        .await;

    let payload = json!({
        "conflicts": [{
            "action": "update",
            "data": sample_row_json("single.lookup.emp", "3205010101970001", "PNS")
        }]
    });
    let (status, body) = send_json(
        &app,
        Method::POST,
        "/employees/bulk-import/resolve",
        Some("tok"),
        Some(payload),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["updated"], 1);
    assert_eq!(body["data"]["failed"], 0);

    let received = mock
        .received_requests()
        .await
        .ok_or("wiremock request recording disabled")?;
    let lookups: Vec<&WireRequest> = received
        .iter()
        .filter(|req| req.url.path() == "/accounts/lookup")
        .collect();
    assert_eq!(lookups.len(), 1);
    let query = lookups[0].url.query().unwrap_or_default();
    assert!(query.contains("username=single.lookup.emp"));
    assert!(query.contains("nik=3205010101970001"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_response_sets_private_no_store_cache_control(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    mount_identity(&mock, &["employees.create"]).await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(&mock)
        .await;

    let xlsx = build_xlsx(
        &TEMPLATE_HEADERS,
        &[vec![
            "Cache Test",
            "3205010101970099",
            "",
            "",
            "PNS",
            "L",
            "Garut",
            "1990-01-01",
            "",
            "",
            "cache.test",
            "Password123!",
        ]],
    )?;
    let boundary = "----employee-cache-boundary-241";
    let body = build_multipart(boundary, "file", "cache.xlsx", &xlsx);
    let req = Request::builder()
        .method(Method::POST)
        .uri("/employees/bulk-import")
        .header("authorization", "Bearer tok")
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .header("content-length", body.len().to_string())
        .body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    assert_eq!(
        resp.headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    Ok(())
}
