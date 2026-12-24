mod common;

use std::collections::HashSet;
use std::io::Cursor;
use std::sync::Arc;

use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use calamine::{DataType, Reader, SheetVisible, Xlsx};
use rust_xlsxwriter::Workbook;
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::students::{StudentsApi, bulk_router, router, upload_router};
use student_service::shared::excel::MAX_IMPORT_FILE_BYTES;
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, TestResult, build_single_server_state};

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const MULTIPART_BOUNDARY: &str = "----mts241BoundaryTest";

const ROUND_TRIP_ROWS: [&[&str]; 7] = [
    &[
        "2410002",
        "0001000002",
        "Ahmad Baru",
        "3204010101100002",
        "L",
        "Bandung",
        "2010-05-17",
        "ahmad@example.com",
        "+62812345678",
        "7",
        "IX-A20",
        "ahmad.baru",
        "TrainRide1234!",
    ],
    &[
        "2410001",
        "0001000099",
        "Konflik DB",
        "3204010101100003",
        "P",
        "Garut",
        "2010-06-18",
        "",
        "",
        "7",
        "IX-A20",
        "konflik.db",
        "TrainRide1234!",
    ],
    &[
        "2410002",
        "0001000004",
        "Duplikat File",
        "3204010101100004",
        "L",
        "Tasik",
        "2010-07-19",
        "",
        "",
        "7",
        "IX-A20",
        "dup.file",
        "TrainRide1234!",
    ],
    &[
        "2410005",
        "0001000005",
        "",
        "3204010101100005",
        "X",
        "Bandung",
        "bad-date",
        "invalid-email",
        "0812-abc",
        "7",
        "IX-A20",
        "invalid.row",
        "short",
    ],
    &[
        "2410006",
        "0001000006",
        "Siti Kedua",
        "3204010101100006",
        "P",
        "Cimahi",
        "2011-01-20",
        "siti@example.com",
        "08129876543",
        "7",
        "IX-A20",
        "siti.kedua",
        "TrainRide1234!",
    ],
    &[
        "2410007",
        "0001000007",
        "Kelas Hilang",
        "3204010101100007",
        "L",
        "Sumedang",
        "2011-02-21",
        "",
        "",
        "7",
        "NO-CLASS",
        "kelas.hilang",
        "TrainRide1234!",
    ],
    &[
        "2410008",
        "0001000001",
        "Konflik NISN",
        "3204010101100008",
        "P",
        "Bogor",
        "2011-03-22",
        "",
        "",
        "7",
        "IX-A20",
        "konflik.nisn",
        "TrainRide1234!",
    ],
];

struct ResolveFixtures {
    grade_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    existing_id: Uuid,
    existing_user: Uuid,
    new_user: Uuid,
    missing_id: Uuid,
}

fn build_app(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<MockIdentityPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let state = build_single_server_state(pool, mock_uri, identity)?;
    Ok(router()
        .merge(bulk_router())
        .merge(upload_router().layer(DefaultBodyLimit::max(6 * 1024 * 1024)))
        .with_state(state))
}

fn test_identities() -> Arc<MockIdentityPort> {
    Arc::new(
        MockIdentityPort::new()
            .with_user(
                "admin-token",
                Uuid::new_v4(),
                &[
                    "students.read",
                    "students.read-personal",
                    "students.create",
                    "students.update",
                ],
            )
            .with_user(
                "read-token",
                Uuid::new_v4(),
                &["students.read", "students.read-personal"],
            )
            .with_user("create-token", Uuid::new_v4(), &["students.create"])
            .with_user("update-token", Uuid::new_v4(), &["students.update"])
            .with_user("empty-token", Uuid::new_v4(), &[]),
    )
}

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: &str,
    content_type: Option<&str>,
    body: Vec<u8>,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"));
    if let Some(ct) = content_type {
        builder = builder.header(CONTENT_TYPE, ct);
    }
    let req = builder.body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 8 * 1024 * 1024).await?.to_vec();
    Ok((status, headers, bytes))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (ct, raw) = match body {
        Some(payload) => (Some("application/json"), payload.to_string().into_bytes()),
        None => (None, Vec::new()),
    };
    let (status, _, bytes) = send_raw(app, method, uri, bearer, ct, raw).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, parsed))
}

fn build_multipart_body(field_name: &str, filename: Option<&str>, content: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(content.len() + 256);
    buf.extend_from_slice(format!("--{MULTIPART_BOUNDARY}\r\n").as_bytes());
    if let Some(name) = filename {
        buf.extend_from_slice(
            format!(
                "Content-Disposition: form-data; name=\"{field_name}\"; filename=\"{name}\"\r\n"
            )
            .as_bytes(),
        );
        buf.extend_from_slice(format!("Content-Type: {XLSX_MIME}\r\n\r\n").as_bytes());
    } else {
        buf.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{field_name}\"\r\n\r\n").as_bytes(),
        );
    }
    buf.extend_from_slice(content);
    buf.extend_from_slice(format!("\r\n--{MULTIPART_BOUNDARY}--\r\n").as_bytes());
    buf
}

async fn send_upload(
    app: &Router,
    bearer: &str,
    field_name: &str,
    filename: Option<&str>,
    content: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let ct = format!("multipart/form-data; boundary={MULTIPART_BOUNDARY}");
    let body = build_multipart_body(field_name, filename, content);
    let (status, _, bytes) = send_raw(
        app,
        Method::POST,
        "/students/bulk-import",
        bearer,
        Some(&ct),
        body,
    )
    .await?;
    let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

fn generate_60_classrooms() -> Vec<String> {
    let mut codes = Vec::with_capacity(60);
    for grade in ["VII", "VIII", "IX"] {
        for room in 1..=20 {
            codes.push(format!("{grade}-A{room:02}"));
        }
    }
    codes
}

async fn insert_student(
    pool: &PgPool,
    user_id: Uuid,
    nis: &str,
    nisn: &str,
    grade_id: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, grade_id) \
         VALUES ($1, $2, $3, 'ACTIVE', $4) RETURNING id",
    )
    .bind(user_id)
    .bind(nis)
    .bind(nisn)
    .bind(grade_id)
    .fetch_one(pool)
    .await
}

async fn insert_enrollment(
    pool: &PgPool,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(pool)
    .await
}

async fn mount_get(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": data })),
        )
        .mount(server)
        .await;
}

async fn mount_get_once(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": data })),
        )
        .expect(1)
        .mount(server)
        .await;
}

async fn mount_post(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("POST"))
        .and(path(endpoint))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": data })),
        )
        .mount(server)
        .await;
}

fn build_round_trip_workbook(headers: &[String]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet().set_name("Template Import Siswa")?;
    for (col, header) in headers.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, header)?;
    }
    for (idx, row) in ROUND_TRIP_ROWS.iter().enumerate() {
        let row_idx = u32::try_from(idx + 1)?;
        for (col_idx, value) in row.iter().enumerate() {
            sheet.write_string(row_idx, u16::try_from(col_idx)?, *value)?;
        }
    }
    Ok(wb.save_to_buffer()?)
}

fn sample_row_json(nis: &str, nisn: &str, username: &str, overrides: Option<Value>) -> Value {
    let mut base = json!({
        "username": username,
        "password": "SantriPass2026!",
        "name": format!("Santri {nis}"),
        "nik": format!("32040110{nis:0>8}"),
        "gender": "MALE",
        "birthPlace": "Bandung",
        "birthDate": "2011-04-12",
        "email": format!("{username}@example.com"),
        "phone": "081234567890",
        "nis": nis,
        "nisn": nisn
    });
    if let (Some(obj), Some(Value::Object(extra))) = (base.as_object_mut(), overrides) {
        for (k, v) in extra {
            obj.insert(k, v);
        }
    }
    base
}

fn assert_template_headers_and_60_classrooms(
    bytes: &[u8],
    classrooms: &[String],
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut wb: Xlsx<_> = Xlsx::new(Cursor::new(bytes))?;
    assert_eq!(
        wb.sheet_names(),
        vec!["Template Import Siswa".to_owned(), "Referensi".to_owned()]
    );
    let meta = wb.sheets_metadata();
    assert_eq!(meta[0].visible, SheetVisible::Visible);
    assert_eq!(meta[1].visible, SheetVisible::Hidden);

    let main = wb.worksheet_range("Template Import Siswa")?;
    let headers: Vec<String> = main
        .rows()
        .next()
        .ok_or("missing template headers")?
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(headers.len(), 13);
    assert_eq!(headers[0], "NIS");
    assert_eq!(headers[12], "Password");

    let refs = wb.worksheet_range("Referensi")?;
    assert_eq!(
        refs.get((59, 2)).and_then(DataType::as_string),
        Some(classrooms[59].clone())
    );
    Ok(headers)
}

fn room_json(id: Uuid, code: &str, grade_id: Uuid) -> Value {
    json!({
        "id": id,
        "code": code,
        "gradeId": grade_id,
        "academicYearId": Uuid::new_v4(),
        "capacity": 30
    })
}

async fn mount_round_trip_mocks(
    mock: &MockServer,
    classrooms: &[String],
    grade_id: Uuid,
    classroom_id: Uuid,
) {
    let grades = [7, 8, 9].map(|level| {
        let id = if level == 7 { grade_id } else { Uuid::new_v4() };
        json!({ "id": id, "name": format!("Kelas {level}"), "level": level })
    });
    mount_get(mock, "/grades/active", json!(grades)).await;
    let rooms: Vec<Value> = classrooms
        .iter()
        .map(|code| {
            let id = if code == "IX-A20" {
                classroom_id
            } else {
                Uuid::new_v4()
            };
            room_json(id, code, grade_id)
        })
        .collect();
    mount_get(mock, "/classrooms/list", json!(rooms)).await;
    let free = json!({ "usernameTaken": false });
    mount_post(mock, "/accounts/lookups", json!([free, free])).await;
}

fn assert_dry_run_results(body: &Value, existing_id: Uuid) -> TestResult {
    let data = &body["data"];
    assert_eq!(data["total"], 7);
    assert_eq!(data["success"], 2);
    assert_eq!(data["conflict"], 3);
    assert_eq!(data["failed"], 2);
    let results = data["results"].as_array().ok_or("results must be array")?;
    assert_eq!(results[0]["row"], 2);
    assert_eq!(results[0]["status"], "SUCCESS");
    assert_eq!(results[0]["data"]["classroomCode"], "IX-A20");
    assert_dry_run_conflicts_and_failures(results, existing_id);
    assert_eq!(results[6]["status"], "CONFLICT");
    assert_eq!(results[6]["existingId"], json!(existing_id));
    assert_eq!(results[6]["issues"][0]["code"], "STUDENT_NISN_EXISTS");
    Ok(())
}

fn assert_dry_run_conflicts_and_failures(results: &[Value], existing_id: Uuid) {
    assert_eq!(results[1]["status"], "CONFLICT");
    assert_eq!(results[1]["existingId"], json!(existing_id));
    assert_eq!(results[2]["status"], "CONFLICT");
    assert!(results[2]["existingId"].is_null());
    assert_eq!(results[2]["issues"][0]["code"], "DUPLICATE_IN_FILE");
    assert_eq!(results[2]["issues"][0]["data"]["row"], 2);
    assert_eq!(results[3]["status"], "FAILED");
    assert_eq!(results[3]["issues"][0]["code"], "PASSWORD_TOO_SHORT");
    assert_eq!(results[3]["issues"][1]["data"]["field"], "name");
    assert_eq!(results[4]["status"], "SUCCESS");
    assert_eq!(results[5]["status"], "FAILED");
}

fn export_profiles_payload(existing_user: Uuid, second_user: Uuid) -> Value {
    json!([
        {
            "userId": existing_user,
            "username": "zaki.user",
            "isActive": false,
            "name": "Zaki Ramadhan",
            "nik": "3204010101100001",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-03-01",
            "email": "zaki@example.com",
            "phone": "08111111111"
        },
        {
            "userId": second_user,
            "username": "ahmad.user",
            "isActive": true,
            "name": "Ahmad Alfian",
            "nik": "3204010101100099",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "2010-04-02T00:00:00.000Z",
            "email": null,
            "phone": null
        }
    ])
}

async fn seed_and_mount_export_fixtures(
    pool: &PgPool,
    mock: &MockServer,
    grade_id: Uuid,
    classroom_id: Uuid,
    existing_id: Uuid,
    existing_user: Uuid,
) -> TestResult {
    let second_user = Uuid::new_v4();
    let second_id =
        insert_student(pool, second_user, "2410099", "0001000099", Some(grade_id)).await?;
    let semester_id = Uuid::new_v4();
    insert_enrollment(pool, existing_id, classroom_id, semester_id).await?;
    insert_enrollment(pool, second_id, classroom_id, semester_id).await?;

    mount_post(
        mock,
        "/profiles/batch",
        export_profiles_payload(existing_user, second_user),
    )
    .await;
    mount_post(
        mock,
        "/grades/by-ids",
        json!([{ "id": grade_id, "name": "Kelas 7", "level": 7 }]),
    )
    .await;
    mount_post(
        mock,
        "/classrooms/by-ids",
        json!([{
            "id": classroom_id,
            "code": "IX-A20",
            "name": "IX-A20",
            "gradeId": grade_id,
            "academicYearId": Uuid::new_v4(),
            "capacity": 30
        }]),
    )
    .await;
    Ok(())
}

fn assert_export_sheet_rows(bytes: &[u8]) -> TestResult {
    let mut wb: Xlsx<_> = Xlsx::new(Cursor::new(bytes))?;
    let rows: Vec<Vec<String>> = wb
        .worksheet_range("Data Siswa")?
        .rows()
        .map(|row| row.iter().map(ToString::to_string).collect())
        .collect();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].len(), 14);
    assert_eq!(rows[1][2], "Ahmad Alfian");
    assert_eq!(rows[1][6], "2010-04-02");
    assert_eq!(rows[1][10], "IX-A20");
    assert_eq!(rows[1][13], "Aktif");
    assert_eq!(rows[2][2], "Zaki Ramadhan");
    assert_eq!(rows[2][13], "Nonaktif");
    Ok(())
}

async fn assert_export_xlsx_responses(app: &Router) -> TestResult {
    let (forbid_status, _, _) = send_raw(
        app,
        Method::GET,
        "/students/export",
        "empty-token",
        None,
        vec![],
    )
    .await?;
    assert_eq!(forbid_status, StatusCode::FORBIDDEN);

    let (status, headers, bytes) = send_raw(
        app,
        Method::GET,
        "/students/export",
        "read-token",
        None,
        vec![],
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some(XLSX_MIME)
    );
    assert_eq!(
        headers
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"students.xlsx\"")
    );
    assert_export_sheet_rows(&bytes)?;

    let (flt_status, _, flt_bytes) = send_raw(
        app,
        Method::GET,
        "/students/export?isActive=true&search=Ahmad",
        "read-token",
        None,
        vec![],
    )
    .await?;
    assert_eq!(flt_status, StatusCode::OK);
    let mut flt_wb: Xlsx<_> = Xlsx::new(Cursor::new(&flt_bytes))?;
    assert_eq!(flt_wb.worksheet_range("Data Siswa")?.rows().count(), 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn export_and_import_template_return_xlsx_headers_and_support_60_active_classrooms_round_trip(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let classrooms = generate_60_classrooms();
    let grade_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    mount_round_trip_mocks(&mock, &classrooms, grade_id, classroom_id).await;

    let app = build_app(pool.clone(), &mock.uri(), test_identities())?;
    let (forbid_tpl, _, _) = send_raw(
        &app,
        Method::GET,
        "/students/import-template",
        "empty-token",
        None,
        vec![],
    )
    .await?;
    assert_eq!(forbid_tpl, StatusCode::FORBIDDEN);

    let (tpl_status, tpl_headers, tpl_bytes) = send_raw(
        &app,
        Method::GET,
        "/students/import-template",
        "read-token",
        None,
        vec![],
    )
    .await?;
    assert_eq!(tpl_status, StatusCode::OK);
    assert_eq!(
        tpl_headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some(XLSX_MIME)
    );
    assert_eq!(
        tpl_headers
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"student_import_template.xlsx\"")
    );
    let headers = assert_template_headers_and_60_classrooms(&tpl_bytes, &classrooms)?;

    let existing_user = Uuid::new_v4();
    let existing_id = insert_student(
        &pool,
        existing_user,
        "2410001",
        "0001000001",
        Some(grade_id),
    )
    .await?;
    let filled = build_round_trip_workbook(&headers)?;

    let (forbid_imp, _) =
        send_upload(&app, "read-token", "file", Some("filled.xlsx"), &filled).await?;
    assert_eq!(forbid_imp, StatusCode::FORBIDDEN);

    let (imp_status, body) =
        send_upload(&app, "create-token", "file", Some("filled.xlsx"), &filled).await?;
    assert_eq!(imp_status, StatusCode::CREATED);
    assert_dry_run_results(&body, existing_id)?;

    let count_after_dry_run: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM students")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count_after_dry_run, 1);

    seed_and_mount_export_fixtures(
        &pool,
        &mock,
        grade_id,
        classroom_id,
        existing_id,
        existing_user,
    )
    .await?;
    assert_export_xlsx_responses(&app).await
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_rejects_missing_file_oversized_file_and_corrupt_non_zip(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = build_app(pool, &mock.uri(), test_identities())?;

    let (missing_status, _) =
        send_upload(&app, "create-token", "other", Some("x.xlsx"), b"abc").await?;
    assert_eq!(missing_status, StatusCode::BAD_REQUEST);

    let (empty_status, _) =
        send_upload(&app, "create-token", "file", Some("empty.xlsx"), b"").await?;
    assert_eq!(empty_status, StatusCode::BAD_REQUEST);

    let mut oversized = vec![0u8; MAX_IMPORT_FILE_BYTES + 1];
    oversized[..4].copy_from_slice(b"PK\x03\x04");
    let (oversized_status, _) =
        send_upload(&app, "create-token", "file", Some("huge.xlsx"), &oversized).await?;
    assert_eq!(oversized_status, StatusCode::PAYLOAD_TOO_LARGE);

    let (non_zip_status, _) = send_upload(
        &app,
        "create-token",
        "file",
        Some("plain.xlsx"),
        b"not a zip file at all",
    )
    .await?;
    assert_eq!(non_zip_status, StatusCode::BAD_REQUEST);

    let (corrupt_status, _) = send_upload(
        &app,
        "create-token",
        "file",
        Some("corrupt.xlsx"),
        b"PK\x03\x04corrupted-zip-payload",
    )
    .await?;
    assert_eq!(corrupt_status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_resolve_requires_both_create_and_update_permissions_and_caps_conflicts_at_1000(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let app = build_app(pool, &mock.uri(), test_identities())?;

    let empty_payload = json!({ "conflicts": [] });
    let (only_create, _) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "create-token",
        Some(empty_payload.clone()),
    )
    .await?;
    assert_eq!(only_create, StatusCode::FORBIDDEN);

    let (only_update, _) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "update-token",
        Some(empty_payload.clone()),
    )
    .await?;
    assert_eq!(only_update, StatusCode::FORBIDDEN);

    let (empty_ok, empty_body) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "admin-token",
        Some(empty_payload),
    )
    .await?;
    assert_eq!(empty_ok, StatusCode::CREATED);
    assert_eq!(empty_body["data"]["total"], 0);

    let too_many: Vec<Value> = (0..1001)
        .map(|idx| {
            json!({
                "action": "skip",
                "data": sample_row_json(
                    &format!("24{idx:04}"),
                    &format!("0010{idx:04}"),
                    &format!("u{idx}"),
                    None,
                )
            })
        })
        .collect();
    let (capped_status, _) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "admin-token",
        Some(json!({ "conflicts": too_many })),
    )
    .await?;
    assert_eq!(capped_status, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn mount_resolve_mocks(mock: &MockServer, f: &ResolveFixtures) {
    let grade = json!({ "id": f.grade_id, "name": "Kelas 7", "level": 7 });
    mount_get_once(mock, "/grades/active", json!([grade])).await;
    let room = room_json(f.classroom_id, "VII-A", f.grade_id);
    mount_get_once(mock, "/classrooms/list", json!([room])).await;
    mount_get(
        mock,
        "/semesters/active",
        json!({
            "id": f.semester_id,
            "academicYearId": Uuid::new_v4(),
            "academicYearName": "2026/2027",
            "semesterTypeName": "Ganjil",
            "semesterTypeCode": "GANJIL",
            "sequence": 1,
            "isActive": true
        }),
    )
    .await;
    mount_post(mock, "/classrooms/by-ids", json!([room])).await;
    mount_resolve_identity_mocks(mock, f).await;
}

async fn mount_resolve_identity_mocks(mock: &MockServer, f: &ResolveFixtures) {
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(body_partial_json(json!({ "username": "new.santri" })))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({ "statusCode": 201, "data": { "id": f.new_user } })),
        )
        .expect(1)
        .mount(mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(body_partial_json(json!({ "username": "dup.account" })))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "code": "ACCOUNT_CONFLICT",
            "message": "Username sudah digunakan"
        })))
        .expect(1)
        .mount(mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{}/profile", f.existing_user)))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "id": Uuid::new_v4(),
                "userId": f.existing_user,
                "name": "Nama Diperbarui",
                "nik": "3204011002410100",
                "gender": "FEMALE",
                "birthPlace": "Garut",
                "birthDate": "2010-08-17"
            }
        })))
        .expect(2)
        .mount(mock)
        .await;
}

fn build_resolve_payload(f: &ResolveFixtures) -> Value {
    let update_overrides = json!({
        "name": "Nama Diperbarui",
        "gender": "FEMALE",
        "birthPlace": "Garut",
        "birthDate": "2010-08-17",
        "grade": 7,
        "classroomCode": "VII-A"
    });
    let new_overrides = json!({ "grade": 7, "classroomCode": "VII-A" });
    json!({
        "conflicts": [
            { "action": "update", "data": sample_row_json("2410200", "0010200001", "new.santri", Some(new_overrides)) },
            { "existingId": f.existing_id, "action": "update", "data": sample_row_json("2410100", "0010100001", "existing.santri", Some(update_overrides)) },
            { "action": "update", "data": sample_row_json("2410100", "0010100001", "nis.lookup", None) },
            { "existingId": f.existing_id, "action": "skip", "data": sample_row_json("2410100", "0010100001", "skip.me", None) },
            { "existingId": f.missing_id, "action": "update", "data": sample_row_json("2410300", "0010300001", "missing.row", None) },
            { "action": "update", "data": sample_row_json("2410400", "0010400001", "dup.account", None) },
            { "action": "update", "data": sample_row_json("2410450", "0010450001", "bad.date", Some(json!({ "birthDate": "not-a-date" }))) }
        ]
    })
}

async fn assert_resolve_argon2_and_db(
    pool: &PgPool,
    mock: &MockServer,
    f: &ResolveFixtures,
) -> TestResult {
    let requests = mock
        .received_requests()
        .await
        .ok_or("expected recorded requests")?;
    let create_req = requests
        .iter()
        .find(|r| {
            r.url.path() == "/accounts"
                && serde_json::from_slice::<Value>(&r.body)
                    .ok()
                    .and_then(|v| v["username"].as_str().map(|s| s == "new.santri"))
                    .unwrap_or(false)
        })
        .ok_or("missing POST /accounts request for new.santri")?;
    let create_body: Value = serde_json::from_slice(&create_req.body)?;
    let hash = create_body["passwordHash"]
        .as_str()
        .ok_or("missing passwordHash")?;
    assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    let parsed_hash = PasswordHash::new(hash).map_err(|e| e.to_string())?;
    Argon2::default()
        .verify_password(b"SantriPass2026!", &parsed_hash)
        .map_err(|e| e.to_string())?;

    let enrolled_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments WHERE classroom_id = $1 AND status = 'ACTIVE'",
    )
    .bind(f.classroom_id)
    .fetch_one(pool)
    .await?;
    assert_eq!(enrolled_count, 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_resolve_hashes_new_rows_with_argon2id_updates_existing_skips_and_records_4xx_errors(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let existing_user = Uuid::new_v4();
    let existing_id = insert_student(&pool, existing_user, "2410100", "0010100001", None).await?;
    let fixtures = ResolveFixtures {
        grade_id: Uuid::new_v4(),
        classroom_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        existing_id,
        existing_user,
        new_user: Uuid::new_v4(),
        missing_id: Uuid::new_v4(),
    };
    mount_resolve_mocks(&mock, &fixtures).await;

    let app = build_app(pool.clone(), &mock.uri(), test_identities())?;
    let (status, body) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "admin-token",
        Some(build_resolve_payload(&fixtures)),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let data = &body["data"];
    assert_eq!(data["total"], 7);
    assert_eq!(data["updated"], 3);
    assert_eq!(data["skipped"], 1);
    assert_eq!(data["failed"], 3);
    let errors = data["errors"].as_array().ok_or("errors must be array")?;
    assert_eq!(errors.len(), 3);
    assert_eq!(errors[0]["index"], 4);
    assert_eq!(errors[0]["existingId"], fixtures.missing_id.to_string());
    assert_eq!(errors[1]["index"], 5);
    assert_eq!(errors[1]["existingId"], "NEW_ROW");
    assert_eq!(errors[2]["index"], 6);
    assert_eq!(errors[2]["existingId"], "NEW_ROW");

    assert_resolve_argon2_and_db(&pool, &mock, &fixtures).await?;
    assert_students_openapi_20_ops();
    Ok(())
}

fn assert_students_openapi_20_ops() {
    let doc = StudentsApi::openapi();
    let paths: HashSet<String> = doc.paths.paths.keys().cloned().collect();
    for expected in [
        "/students/export",
        "/students/import-template",
        "/students/bulk-import",
        "/students/bulk-import/resolve",
    ] {
        assert!(paths.contains(expected), "missing OpenAPI path {expected}");
    }
    let op_count: usize = doc
        .paths
        .paths
        .values()
        .map(|item| {
            [
                item.get.is_some(),
                item.post.is_some(),
                item.put.is_some(),
                item.patch.is_some(),
                item.delete.is_some(),
            ]
            .into_iter()
            .filter(|present| *present)
            .count()
        })
        .sum();
    assert_eq!(op_count, 21);
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_resolve_fails_fast_503_immediately_when_identity_service_is_down(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(500).set_body_string("identity exploded"))
        .expect(2)
        .mount(&mock)
        .await;

    let app = build_app(pool.clone(), &mock.uri(), test_identities())?;
    let payload = json!({
        "conflicts": [
            {
                "action": "update",
                "data": sample_row_json("2410501", "0010500001", "row.one", None)
            },
            {
                "action": "update",
                "data": sample_row_json("2410502", "0010500002", "row.two", None)
            },
            {
                "action": "update",
                "data": sample_row_json("2410503", "0010500003", "row.three", None)
            }
        ]
    });

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "admin-token",
        Some(payload),
    )
    .await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    let requests = mock
        .received_requests()
        .await
        .ok_or("expected recorded requests")?;
    let account_calls = requests
        .iter()
        .filter(|r| r.url.path() == "/accounts")
        .count();
    assert_eq!(account_calls, 2, "one row, asked again once");

    let student_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM students")
        .fetch_one(&pool)
        .await?;
    assert_eq!(student_count, 0);
    Ok(())
}

fn build_single_row_workbook(row: &[&str]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let headers = [
        "NIS",
        "NISN",
        "Nama",
        "NIK",
        "Jenis Kelamin",
        "Tempat Lahir",
        "Tanggal Lahir",
        "Email",
        "Telepon",
        "Tingkat",
        "Kelas",
        "Username",
        "Password",
    ];
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet().set_name("Template Import Siswa")?;
    for (col, header) in headers.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, *header)?;
    }
    for (col, value) in row.iter().enumerate() {
        sheet.write_string(1, u16::try_from(col)?, *value)?;
    }
    Ok(wb.save_to_buffer()?)
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_fails_a_row_with_an_unknown_classroom_code(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let grade = json!({ "id": Uuid::new_v4(), "name": "Kelas 7", "level": 7 });
    mount_get_once(&mock, "/grades/active", json!([grade])).await;
    mount_get_once(&mock, "/classrooms/list", json!([])).await;

    let xlsx = build_single_row_workbook(&[
        "2410901",
        "0001090001",
        "Siswa Traversal",
        "3204010101100901",
        "L",
        "Bandung",
        "2010-05-17",
        "",
        "",
        "7",
        "..",
        "siswa.dot",
        "TrainRide1234!",
    ])?;

    let app = build_app(pool, &mock.uri(), test_identities())?;
    let (status, body) = send_upload(&app, "create-token", "file", Some("dot.xlsx"), &xlsx).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["total"], 1);
    assert_eq!(body["data"]["failed"], 1);
    assert_eq!(body["data"]["results"][0]["status"], "FAILED");
    let issue = &body["data"]["results"][0]["issues"][0];
    assert_eq!(issue["code"], "CLASSROOM_CODE_NOT_FOUND");
    assert_eq!(issue["data"]["code"], "..");
    mock.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_import_resolve_update_leaves_postgres_untouched_when_identity_update_profile_returns_409(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let old_grade_id = Uuid::new_v4();
    let new_grade_id = Uuid::new_v4();
    let existing_user = Uuid::new_v4();
    let existing_id = insert_student(
        &pool,
        existing_user,
        "2410777",
        "0010777001",
        Some(old_grade_id),
    )
    .await?;

    let grade = json!({ "id": new_grade_id, "name": "Kelas 8", "level": 8 });
    mount_get_once(&mock, "/grades/active", json!([grade])).await;
    mount_get_once(&mock, "/classrooms/list", json!([])).await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{existing_user}/profile")))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "code": "NIK_EXISTS",
            "message": "NIK sudah digunakan"
        })))
        .expect(1)
        .mount(&mock)
        .await;

    let app = build_app(pool.clone(), &mock.uri(), test_identities())?;
    let payload = json!({
        "conflicts": [{
            "existingId": existing_id,
            "action": "update",
            "data": sample_row_json(
                "2410888",
                "0010888001",
                "existing.conflict",
                Some(json!({ "grade": 8 }))
            )
        }]
    });
    let (status, body) = send_json(
        &app,
        Method::POST,
        "/students/bulk-import/resolve",
        "admin-token",
        Some(payload),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["updated"], 0);
    assert_eq!(body["data"]["failed"], 1);
    assert_eq!(
        body["data"]["errors"][0]["existingId"],
        existing_id.to_string()
    );

    let row: (String, String, Option<Uuid>) =
        sqlx::query_as("SELECT nis, nisn, grade_id FROM students WHERE id = $1")
            .bind(existing_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(
        row,
        (
            "2410777".to_owned(),
            "0010777001".to_owned(),
            Some(old_grade_id)
        )
    );
    mock.verify().await;
    Ok(())
}
