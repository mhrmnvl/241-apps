use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::platform::academic_lookup::HttpAcademicLookup;
use counseling_service::platform::hr_lookup::HttpHrLookup;
use counseling_service::platform::profile_lookup::HttpProfileLookup;
use counseling_service::platform::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct SpyStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    put_calls: AtomicUsize,
}

impl SpyStorage {
    fn put_count(&self) -> usize {
        self.put_calls.load(Ordering::SeqCst)
    }

    async fn contains(&self, key: &str) -> bool {
        self.objects.lock().await.contains_key(key)
    }

    async fn keys(&self) -> Vec<String> {
        self.objects.lock().await.keys().cloned().collect()
    }
}

#[async_trait]
impl ObjectStoragePort for SpyStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.put_calls.fetch_add(1, Ordering::SeqCst);
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        self.objects
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

struct TestIds {
    read_user: Uuid,
    staff_user: Uuid,
    update_user: Uuid,
    delete_user: Uuid,
    letter_user: Uuid,
    student_id: Uuid,
    student_user_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
}

impl TestIds {
    fn generate() -> Self {
        Self {
            read_user: Uuid::new_v4(),
            staff_user: Uuid::new_v4(),
            update_user: Uuid::new_v4(),
            delete_user: Uuid::new_v4(),
            letter_user: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            student_user_id: Uuid::new_v4(),
            classroom_id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
        }
    }
}

fn make_app(
    pool: PgPool,
    mock_uri: &str,
    storage: Arc<dyn ObjectStoragePort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = CounselingState {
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
        storage,
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        hr_lookup: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client,
            mock_uri.to_owned(),
            Duration::ZERO,
        )),
    };
    Ok(build_router(state))
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "staff@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_student_mocks(server: &MockServer, ids: &TestIds) {
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.student_id, "userId": ids.student_user_id, "nis": "2026001" }]
        })))
        .mount(server)
        .await;

    Mock::given(method("GET"))
        .and(path("/students/directory"))
        .and(query_param("status", "ACTIVE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.student_id,
                "userId": ids.student_user_id,
                "nis": "2026001",
                "nisn": "0011223344",
                "activeClassroomId": ids.classroom_id
            }]
        })))
        .mount(server)
        .await;
}

async fn mount_academic_and_profile_mocks(server: &MockServer, ids: &TestIds) {
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.classroom_id, "code": "7A", "name": "VII-A", "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4() }]
        })))
        .mount(server)
        .await;

    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": ids.semester_id, "academicYearId": Uuid::new_v4(), "academicYearName": "2026/2027", "typeName": "Ganjil", "isActive": true }
        })))
        .mount(server)
        .await;

    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": ids.student_user_id, "name": "Ahmad Fauzi" },
                { "userId": ids.staff_user, "name": "Ustadz Hasan" }
            ]
        })))
        .mount(server)
        .await;

    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(server)
        .await;
}

async fn mount_all_defaults(server: &MockServer, ids: &TestIds) {
    mount_identity(
        server,
        "tok-read",
        ids.read_user,
        &["counseling-incidents.read"],
    )
    .await;
    mount_identity(
        server,
        "tok-staff",
        ids.staff_user,
        &[
            "counseling-incidents.read",
            "counseling-incidents.create",
            "counseling-incidents.update",
            "counseling-incidents.delete",
        ],
    )
    .await;
    mount_identity(
        server,
        "tok-update",
        ids.update_user,
        &["counseling-incidents.update"],
    )
    .await;
    mount_identity(
        server,
        "tok-delete",
        ids.delete_user,
        &["counseling-incidents.delete"],
    )
    .await;
    mount_identity(
        server,
        "tok-letter",
        ids.letter_user,
        &["counseling-letters.read"],
    )
    .await;
    mount_student_mocks(server, ids).await;
    mount_academic_and_profile_mocks(server, ids).await;
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"));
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

struct UploadReq<'a> {
    incident_id: &'a str,
    bearer: &'a str,
    file_name: &'a str,
    content_type: &'a str,
    file_bytes: &'a [u8],
    caption: Option<&'a str>,
    sort_order: Option<i32>,
}

fn build_multipart_body(boundary: &str, upload: &UploadReq<'_>) -> Vec<u8> {
    let mut body = Vec::new();
    if let Some(cap) = upload.caption {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"caption\"\r\n\r\n{cap}\r\n"
            )
            .as_bytes(),
        );
    }
    if let Some(order) = upload.sort_order {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"sortOrder\"\r\n\r\n{order}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\nContent-Type: {}\r\n\r\n",
            upload.file_name, upload.content_type
        )
        .as_bytes(),
    );
    body.extend_from_slice(upload.file_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

async fn upload_evidence(
    app: &Router,
    upload: UploadReq<'_>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----counseling-boundary-1234";
    let body = build_multipart_body(boundary, &upload);
    let req = Request::builder()
        .method(Method::POST)
        .uri(format!(
            "/counseling-incidents/{}/evidences",
            upload.incident_id
        ))
        .header("authorization", format!("Bearer {}", upload.bearer))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn create_sample_incident(
    app: &Router,
    student_id: Uuid,
    rule_id: Option<Uuid>,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, created) = send_json(
        app,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({
            "kind": "VIOLATION",
            "studentId": student_id,
            "ethicsRuleId": rule_id,
            "occurredOn": "2026-08-12",
            "occurredTime": "08:10",
            "summary": "  Tidak memakai peci saat upacara  ",
            "location": "Lapangan Madrasah"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(created)
}

#[sqlx::test(migrations = "./migrations")]
async fn incidents_crud_enforces_permissions_and_validation(pool: PgPool) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;

    let rule_id: Uuid = sqlx::query_scalar(
        "INSERT INTO ethics_rules (code, article, title, description, severity, points)
         VALUES ('ET-201', 'Pasal 8', 'Seragam Tidak Rapi', 'Tidak memakai atribut lengkap', 'MODERATE', 15)
         RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    let app = make_app(pool, &mock.uri(), storage)?;

    let (post_403, _) = send_json(
        &app,
        Method::POST,
        "/counseling-incidents",
        "tok-read",
        Some(json!({ "kind": "VIOLATION", "studentId": ids.student_id, "occurredOn": "2026-08-12", "summary": "Test" })),
    )
    .await?;
    assert_eq!(post_403, StatusCode::FORBIDDEN);

    let (bad_tardiness, _) = send_json(
        &app,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({ "kind": "TARDINESS", "studentId": ids.student_id, "occurredOn": "2026-08-12", "occurredTime": "7:5", "summary": "Terlambat" })),
    )
    .await?;
    assert_eq!(bad_tardiness, StatusCode::BAD_REQUEST);

    let (bad_rule, _) = send_json(
        &app,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({ "kind": "VIOLATION", "studentId": ids.student_id, "ethicsRuleId": Uuid::new_v4(), "occurredOn": "2026-08-12", "summary": "Test" })),
    )
    .await?;
    assert_eq!(bad_rule, StatusCode::BAD_REQUEST);

    let created = create_sample_incident(&app, ids.student_id, Some(rule_id)).await?;
    assert_eq!(created["data"]["studentNameSnapshot"], "Ahmad Fauzi");
    assert_eq!(created["data"]["studentNisSnapshot"], "2026001");
    assert_eq!(created["data"]["classroomNameSnapshot"], "VII-A");
    assert_eq!(created["data"]["semesterId"], ids.semester_id.to_string());
    assert_eq!(created["data"]["severity"], "MODERATE");
    assert_eq!(created["data"]["points"], 15);
    assert_eq!(created["data"]["ethicsRuleCode"], "ET-201");
    assert_eq!(created["data"]["reportedByName"], "Ustadz Hasan");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn incidents_update_list_delete_and_tardiness_invariants(pool: PgPool) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage)?;

    let created = create_sample_incident(&app, ids.student_id, None).await?;
    let incident_id = created["data"]["id"].as_str().ok_or("missing id")?;

    let (tardiness_201, tardiness) = send_json(
        &app,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({ "kind": "TARDINESS", "studentId": ids.student_id, "occurredOn": "2026-08-13", "occurredTime": "07:15", "summary": "Terlambat" })),
    )
    .await?;
    assert_eq!(tardiness_201, StatusCode::CREATED);
    assert_eq!(tardiness["data"]["severity"], "LIGHT");
    assert_eq!(tardiness["data"]["points"], 0);
    let tardiness_id = tardiness["data"]["id"].as_str().ok_or("missing id")?;

    let (clear_400, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-incidents/{tardiness_id}"),
        "tok-update",
        Some(json!({ "occurredTime": null })),
    )
    .await?;
    assert_eq!(clear_400, StatusCode::BAD_REQUEST);

    let (patch_403, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-incidents/{incident_id}"),
        "tok-read",
        Some(json!({ "status": "RESOLVED" })),
    )
    .await?;
    assert_eq!(patch_403, StatusCode::FORBIDDEN);

    let (patch_200, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-incidents/{incident_id}"),
        "tok-update",
        Some(json!({ "status": "RESOLVED", "actionTaken": "Pembinaan", "location": null })),
    )
    .await?;
    assert_eq!(patch_200, StatusCode::OK);
    assert_eq!(patched["data"]["status"], "RESOLVED");
    assert!(patched["data"]["location"].is_null());

    let (list_200, listed) = send_json(
        &app,
        Method::GET,
        "/counseling-incidents?kind=VIOLATION&status=RESOLVED&sortBy=occurredOn&sortOrder=desc",
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(list_200, StatusCode::OK);
    assert_eq!(listed["meta"]["total"], 1);

    let (del_403, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-incidents/{incident_id}"),
        "tok-update",
        None,
    )
    .await?;
    assert_eq!(del_403, StatusCode::FORBIDDEN);

    let (del_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-incidents/{incident_id}"),
        "tok-delete",
        None,
    )
    .await?;
    assert_eq!(del_200, StatusCode::OK);

    let (get_404, _) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-incidents/{incident_id}"),
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(get_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn incident_create_fails_closed_when_student_lookup_fails_or_missing(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_identity(
        &mock,
        "tok-staff",
        ids.staff_user,
        &["counseling-incidents.create"],
    )
    .await;

    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri(), storage.clone())?;
    let (missing_400, body) = send_json(
        &app,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({ "kind": "VIOLATION", "studentId": ids.student_id, "occurredOn": "2026-08-12", "summary": "Test" })),
    )
    .await?;
    assert_eq!(missing_400, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "STUDENT_NOT_FOUND");

    let mock_down = MockServer::start().await;
    mount_identity(
        &mock_down,
        "tok-staff",
        ids.staff_user,
        &["counseling-incidents.create"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&mock_down)
        .await;
    let app_down = make_app(pool, &mock_down.uri(), storage)?;
    let (down_503, _) = send_json(
        &app_down,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({ "kind": "VIOLATION", "studentId": ids.student_id, "occurredOn": "2026-08-12", "summary": "Test" })),
    )
    .await?;
    assert_eq!(down_503, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn incident_evidences_rejects_spoofed_html_and_streams_valid_png(pool: PgPool) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage.clone())?;

    let created = create_sample_incident(&app, ids.student_id, None).await?;
    let incident_id = created["data"]["id"].as_str().ok_or("missing id")?;

    let (upload_403, _) = upload_evidence(
        &app,
        UploadReq {
            incident_id,
            bearer: "tok-read",
            file_name: "foto.png",
            content_type: "image/png",
            file_bytes: &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x01],
            caption: None,
            sort_order: None,
        },
    )
    .await?;
    assert_eq!(upload_403, StatusCode::FORBIDDEN);
    assert_eq!(storage.put_count(), 0);

    let (spoof_400, spoof_body) = upload_evidence(
        &app,
        UploadReq {
            incident_id,
            bearer: "tok-staff",
            file_name: "bukti.jpg",
            content_type: "image/jpeg",
            file_bytes: b"<html><script>alert(1)</script></html>",
            caption: Some("Spoof"),
            sort_order: Some(1),
        },
    )
    .await?;
    assert_eq!(spoof_400, StatusCode::BAD_REQUEST);
    assert_eq!(spoof_body["code"], "INVALID_FILE_TYPE");
    assert_eq!(storage.put_count(), 0);

    let png_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x01, 0x02];
    let (png_201, png_body) = upload_evidence(
        &app,
        UploadReq {
            incident_id,
            bearer: "tok-update",
            file_name: "bukti-nyata.png",
            content_type: "image/png",
            file_bytes: &png_bytes,
            caption: Some("Foto kursi rusak"),
            sort_order: Some(2),
        },
    )
    .await?;
    assert_eq!(png_201, StatusCode::CREATED);
    assert_eq!(storage.put_count(), 1);
    let att_id = png_body["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing attachment id")?;

    let stream = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{att_id}/content"))
                .header("authorization", "Bearer tok-read")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(stream.status(), StatusCode::OK);
    assert_eq!(
        stream
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    let bytes = to_bytes(stream.into_body(), 1024 * 1024).await?;
    assert_eq!(bytes.as_ref(), png_bytes.as_slice());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn incident_evidences_allows_over_1mb_upload_while_json_stays_capped_and_preserves_letter_refs(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool.clone(), &mock.uri(), storage.clone())?;

    let huge_json = serde_json::to_vec(&json!({ "summary": "x".repeat(1_200_000) }))?;
    let json_req = Request::builder()
        .method(Method::POST)
        .uri("/counseling-incidents")
        .header("authorization", "Bearer tok-staff")
        .header("content-type", "application/json")
        .body(Body::from(huge_json))?;
    assert_eq!(
        app.clone().oneshot(json_req).await?.status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );

    let created = create_sample_incident(&app, ids.student_id, None).await?;
    let incident_id = created["data"]["id"].as_str().ok_or("missing id")?;

    let mut large_pdf = b"%PDF-1.7\n".to_vec();
    large_pdf.resize(1_500_000, b'0');
    let (pdf_201, pdf_body) = upload_evidence(
        &app,
        UploadReq {
            incident_id,
            bearer: "tok-staff",
            file_name: "berita-acara.pdf",
            content_type: "application/pdf",
            file_bytes: &large_pdf,
            caption: Some("PDF > 1MB"),
            sort_order: Some(1),
        },
    )
    .await?;
    assert_eq!(pdf_201, StatusCode::CREATED);
    let ev1_id = pdf_body["data"]["id"].as_str().ok_or("missing ev1")?;
    let att1_id = pdf_body["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing att1")?;

    let (png_201, png_body) = upload_evidence(
        &app,
        UploadReq {
            incident_id,
            bearer: "tok-staff",
            file_name: "hapus.png",
            content_type: "image/png",
            file_bytes: &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00],
            caption: None,
            sort_order: Some(2),
        },
    )
    .await?;
    assert_eq!(png_201, StatusCode::CREATED);
    let ev2_id = png_body["data"]["id"].as_str().ok_or("missing ev2")?;
    let att2_id = png_body["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing att2")?;

    let letter_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters (letter_type, letter_year, letter_date, city, subject, subject_kind, student_id, body_text, created_by_user_id)
         VALUES ('WARNING_LETTER', 2026, '2026-08-14', 'Bandung', 'SP 1', 'STUDENT', $1, 'Isi surat', $2)
         RETURNING id",
    )
    .bind(ids.student_id)
    .bind(ids.staff_user)
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO counseling_letter_attachments (letter_id, attachment_id, source_incident_evidence_id, label)
         VALUES ($1, $2, $3, 'Lampiran PDF')",
    )
    .bind(letter_id)
    .bind(Uuid::parse_str(att1_id)?)
    .bind(Uuid::parse_str(ev1_id)?)
    .execute(&pool)
    .await?;

    let (del_1, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-incidents/{incident_id}/evidences/{ev1_id}"),
        "tok-update",
        None,
    )
    .await?;
    assert_eq!(del_1, StatusCode::OK);
    assert!(
        storage
            .contains(&format!("counseling/incidents/{att1_id}.pdf"))
            .await
    );

    let letter_stream = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{att1_id}/content"))
                .header("authorization", "Bearer tok-letter")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(letter_stream.status(), StatusCode::OK);

    let (del_2, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-incidents/{incident_id}/evidences/{ev2_id}"),
        "tok-delete",
        None,
    )
    .await?;
    assert_eq!(del_2, StatusCode::OK);
    assert!(
        !storage
            .contains(&format!("counseling/incidents/{att2_id}.png"))
            .await
    );
    assert_eq!(
        storage.keys().await,
        vec![format!("counseling/incidents/{att1_id}.pdf")]
    );
    Ok(())
}
