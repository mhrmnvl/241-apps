use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::clients::academic_lookup::HttpAcademicLookup;
use counseling_service::clients::employee_lookup::HttpEmployeeLookup;
use counseling_service::clients::profile_lookup::HttpProfileLookup;
use counseling_service::clients::student_lookup::HttpStudentLookup;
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
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct SpyStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
}

impl SpyStorage {
    async fn contains(&self, key: &str) -> bool {
        self.objects.lock().await.contains_key(key)
    }

    async fn len(&self) -> usize {
        self.objects.lock().await.len()
    }
}

#[async_trait]
impl ObjectStoragePort for SpyStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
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
    manage_user: Uuid,
    pic_user: Uuid,
    other_user: Uuid,
    semester_id: Uuid,
}

impl TestIds {
    fn generate() -> Self {
        Self {
            read_user: Uuid::new_v4(),
            manage_user: Uuid::new_v4(),
            pic_user: Uuid::new_v4(),
            other_user: Uuid::new_v4(),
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
        employee_lookup: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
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

async fn mount_defaults(server: &MockServer, ids: &TestIds) {
    mount_identity(
        server,
        "tok-read",
        ids.read_user,
        &["counseling-activities.read"],
    )
    .await;
    mount_identity(
        server,
        "tok-manage",
        ids.manage_user,
        &["counseling-activities.read", "counseling-activities.manage"],
    )
    .await;
    mount_identity(
        server,
        "tok-other",
        ids.other_user,
        &["counseling-ethics.read"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": ids.pic_user, "username": "user", "isActive": true, "name": "Ustadzah Aisyah" },
                { "userId": ids.manage_user, "username": "user", "isActive": true, "name": "Ustadz Umar" }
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

struct DocUploadReq<'a> {
    activity_id: &'a str,
    bearer: &'a str,
    doc_type: &'a str,
    title: &'a str,
    notes: Option<&'a str>,
    sort_order: Option<i32>,
    file_name: &'a str,
    content_type: &'a str,
    file_bytes: &'a [u8],
}

fn build_doc_multipart(boundary: &str, r: &DocUploadReq<'_>) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, val) in [("docType", r.doc_type), ("title", r.title)] {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{val}\r\n"
            )
            .as_bytes(),
        );
    }
    if let Some(notes) = r.notes {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"notes\"\r\n\r\n{notes}\r\n"
            )
            .as_bytes(),
        );
    }
    if let Some(order) = r.sort_order {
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
            r.file_name, r.content_type
        )
        .as_bytes(),
    );
    body.extend_from_slice(r.file_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

async fn send_doc_upload(
    app: &Router,
    req_data: DocUploadReq<'_>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----ActivityDocBoundary";
    let body = build_doc_multipart(boundary, &req_data);
    let req = Request::builder()
        .method(Method::POST)
        .uri(format!(
            "/counseling-activities/{}/documents",
            req_data.activity_id
        ))
        .header("authorization", format!("Bearer {}", req_data.bearer))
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

async fn create_sample_activity(
    app: &Router,
    ids: &TestIds,
) -> Result<String, Box<dyn std::error::Error>> {
    let (create_st, created) = send_json(
        app,
        Method::POST,
        "/counseling-activities",
        Some("tok-manage"),
        Some(json!({
            "title": "LDKS OSIS 2026", "category": "LDKS",
            "semesterId": ids.semester_id, "academicYearLabel": "2026/2027",
            "startDate": "2026-09-10", "endDate": "2026-09-12",
            "location": "Lembang", "picUserId": ids.pic_user,
            "participantCount": 60, "summary": "Latihan Dasar Kepemimpinan Siswa"
        })),
    )
    .await?;
    assert_eq!(create_st, StatusCode::CREATED);
    assert_eq!(created["data"]["picNameSnapshot"], "Ustadzah Aisyah");
    assert_eq!(created["data"]["status"], "PLANNED");
    Ok(created["data"]["id"].as_str().ok_or("missing")?.to_owned())
}

#[sqlx::test(migrations = "./migrations")]
async fn activities_permissions_and_validation(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_defaults(&mock, &ids).await;
    let storage = Arc::new(SpyStorage::default());
    let app = make_app(pool, &mock.uri(), storage)?;

    let (unauth, _) = send_json(&app, Method::GET, "/counseling-activities", None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (forbidden_read, _) = send_json(
        &app,
        Method::GET,
        "/counseling-activities",
        Some("tok-other"),
        None,
    )
    .await?;
    assert_eq!(forbidden_read, StatusCode::FORBIDDEN);

    let (forbidden_create, _) = send_json(
        &app,
        Method::POST,
        "/counseling-activities",
        Some("tok-read"),
        Some(json!({
            "title": "LDKS", "category": "LDKS",
            "startDate": "2026-09-10", "endDate": "2026-09-12"
        })),
    )
    .await?;
    assert_eq!(forbidden_create, StatusCode::FORBIDDEN);

    let (bad_range, _) = send_json(
        &app,
        Method::POST,
        "/counseling-activities",
        Some("tok-manage"),
        Some(json!({
            "title": "LDKS", "category": "LDKS",
            "startDate": "2026-09-12", "endDate": "2026-09-10"
        })),
    )
    .await?;
    assert_eq!(bad_range, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn verify_rejected_doc_uploads(
    app: &Router,
    storage: &SpyStorage,
    act_id: &str,
) -> TestResult {
    let (spoof_st, spoof_body) = send_doc_upload(
        app,
        DocUploadReq {
            activity_id: act_id,
            bearer: "tok-manage",
            doc_type: "PROPOSAL",
            title: "File Palsu",
            notes: None,
            sort_order: None,
            file_name: "spoof.pdf",
            content_type: "application/pdf",
            file_bytes: b"<html>not-a-pdf</html>",
        },
    )
    .await?;
    assert_eq!(spoof_st, StatusCode::BAD_REQUEST);
    assert_eq!(spoof_body["code"], "INVALID_FILE_TYPE");
    assert_eq!(storage.len().await, 0);

    let (doc_forbidden, _) = send_doc_upload(
        app,
        DocUploadReq {
            activity_id: act_id,
            bearer: "tok-read",
            doc_type: "PROPOSAL",
            title: "Proposal",
            notes: None,
            sort_order: None,
            file_name: "proposal.pdf",
            content_type: "application/pdf",
            file_bytes: b"%PDF-1.7\n1 0 obj",
        },
    )
    .await?;
    assert_eq!(doc_forbidden, StatusCode::FORBIDDEN);
    Ok(())
}

async fn upload_pdf_and_png(
    app: &Router,
    storage: &SpyStorage,
    act_id: &str,
    pdf_bytes: &[u8],
) -> Result<(String, String, String), Box<dyn std::error::Error>> {
    let (pdf_st, pdf_doc) = send_doc_upload(
        app,
        DocUploadReq {
            activity_id: act_id,
            bearer: "tok-manage",
            doc_type: "PROPOSAL",
            title: "Proposal LDKS",
            notes: Some("Disetujui kepala madrasah"),
            sort_order: Some(1),
            file_name: "proposal.pdf",
            content_type: "application/pdf",
            file_bytes: pdf_bytes,
        },
    )
    .await?;
    assert_eq!(pdf_st, StatusCode::CREATED);
    let pdf_doc_id = pdf_doc["data"]["id"].as_str().ok_or("missing")?.to_owned();
    let pdf_att_id = pdf_doc["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing")?
        .to_owned();

    let png_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x01];
    let (png_st, png_doc) = send_doc_upload(
        app,
        DocUploadReq {
            activity_id: act_id,
            bearer: "tok-manage",
            doc_type: "PHOTO",
            title: "Foto Pembukaan",
            notes: None,
            sort_order: Some(2),
            file_name: "pembukaan.png",
            content_type: "image/png",
            file_bytes: &png_bytes,
        },
    )
    .await?;
    assert_eq!(png_st, StatusCode::CREATED);
    let png_att_id = png_doc["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing")?
        .to_owned();
    assert_eq!(storage.len().await, 2);
    Ok((pdf_doc_id, pdf_att_id, png_att_id))
}

async fn upload_valid_docs_and_verify_stream(
    app: &Router,
    storage: &SpyStorage,
    act_id: &str,
) -> Result<(String, String, String), Box<dyn std::error::Error>> {
    verify_rejected_doc_uploads(app, storage, act_id).await?;
    let pdf_bytes = b"%PDF-1.7\n1 0 obj\n%%EOF".to_vec();
    let (pdf_doc_id, pdf_att_id, png_att_id) =
        upload_pdf_and_png(app, storage, act_id, &pdf_bytes).await?;

    let stream_resp = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{pdf_att_id}/content"))
                .header("authorization", "Bearer tok-read")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(stream_resp.status(), StatusCode::OK);
    let streamed = to_bytes(stream_resp.into_body(), 1024 * 1024).await?;
    assert_eq!(streamed.as_ref(), pdf_bytes.as_slice());
    Ok((pdf_doc_id, pdf_att_id, png_att_id))
}

async fn verify_activity_list(app: &Router, semester_id: Uuid) -> TestResult {
    let (list_st, list_body) = send_json(
        app,
        Method::GET,
        &format!(
            "/counseling-activities?category=LDKS&semesterId={semester_id}&status=PLANNED&search=OSIS&sortBy=startDate&sortOrder=asc"
        ),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);
    assert_eq!(list_body["data"][0]["documentCount"], 2);
    assert_eq!(list_body["data"][0]["linkedLetterCount"], 1);
    Ok(())
}

async fn verify_activity_detail_and_patch(
    app: &Router,
    ids: &TestIds,
    act_id: &str,
    letter_id: Uuid,
) -> TestResult {
    let (get_st, detail) = send_json(
        app,
        Method::GET,
        &format!("/counseling-activities/{act_id}"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(get_st, StatusCode::OK);
    assert_eq!(
        detail["data"]["documents"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(
        detail["data"]["linkedLetters"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        detail["data"]["linkedLetters"][0]["id"],
        letter_id.to_string()
    );
    assert_eq!(
        detail["data"]["linkedLetters"][0]["letterType"],
        "DISPENSATION"
    );
    assert_eq!(
        detail["data"]["linkedLetters"][0]["letterNumber"],
        "001/MTs-241/SDIS/IX/2026"
    );

    let (patch_st, patched) = send_json(
        app,
        Method::PATCH,
        &format!("/counseling-activities/{act_id}"),
        Some("tok-manage"),
        Some(json!({ "status": "ONGOING", "picUserId": ids.manage_user })),
    )
    .await?;
    assert_eq!(patch_st, StatusCode::OK);
    assert_eq!(patched["data"]["status"], "ONGOING");
    assert_eq!(patched["data"]["picNameSnapshot"], "Ustadz Umar");
    Ok(())
}

async fn verify_doc_delete(
    app: &Router,
    storage: &SpyStorage,
    act_id: &str,
    pdf_doc_id: &str,
    pdf_key: &str,
) -> TestResult {
    let (del_doc_forbidden, _) = send_json(
        app,
        Method::DELETE,
        &format!("/counseling-activities/{act_id}/documents/{pdf_doc_id}"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(del_doc_forbidden, StatusCode::FORBIDDEN);

    let (del_doc_ok, _) = send_json(
        app,
        Method::DELETE,
        &format!("/counseling-activities/{act_id}/documents/{pdf_doc_id}"),
        Some("tok-manage"),
        None,
    )
    .await?;
    assert_eq!(del_doc_ok, StatusCode::NO_CONTENT);
    assert!(!storage.contains(pdf_key).await);
    Ok(())
}

async fn verify_doc_and_activity_cleanup(
    app: &Router,
    storage: &SpyStorage,
    act_id: &str,
    doc_ids: (&str, &str, &str),
) -> TestResult {
    let (pdf_doc_id, pdf_att_id, png_att_id) = doc_ids;
    let pdf_key = format!("counseling/activities/{pdf_att_id}.pdf");
    let png_key = format!("counseling/activities/{png_att_id}.png");
    assert!(storage.contains(&pdf_key).await);
    assert!(storage.contains(&png_key).await);

    verify_doc_delete(app, storage, act_id, pdf_doc_id, &pdf_key).await?;

    let (del_act_ok, _) = send_json(
        app,
        Method::DELETE,
        &format!("/counseling-activities/{act_id}"),
        Some("tok-manage"),
        None,
    )
    .await?;
    assert_eq!(del_act_ok, StatusCode::NO_CONTENT);
    assert!(!storage.contains(&png_key).await);

    let (get_deleted, _) = send_json(
        app,
        Method::GET,
        &format!("/counseling-activities/{act_id}"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(get_deleted, StatusCode::NOT_FOUND);
    Ok(())
}

async fn verify_detail_patch_and_cleanup(
    app: &Router,
    storage: &SpyStorage,
    ids: &TestIds,
    act_id: &str,
    letter_id: Uuid,
    doc_ids: (&str, &str, &str),
) -> TestResult {
    verify_activity_list(app, ids.semester_id).await?;
    verify_activity_detail_and_patch(app, ids, act_id, letter_id).await?;
    verify_doc_and_activity_cleanup(app, storage, act_id, doc_ids).await
}

#[sqlx::test(migrations = "./migrations")]
async fn activities_crud_documents_linked_letters_and_cleanup(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_defaults(&mock, &ids).await;
    let storage = Arc::new(SpyStorage::default());
    let app = make_app(pool.clone(), &mock.uri(), storage.clone())?;

    let act_id = create_sample_activity(&app, &ids).await?;
    let (pdf_doc_id, pdf_att_id, png_att_id) =
        upload_valid_docs_and_verify_stream(&app, &storage, &act_id).await?;

    let act_uuid = Uuid::parse_str(&act_id)?;
    let letter_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters
            (letter_type, status, letter_year, letter_date, city, subject, subject_kind,
             letter_number, body_text, activity_id, created_by_id)
         VALUES ('DISPENSATION', 'ISSUED', 2026, '2026-09-08', 'Bandung',
                 'Dispensasi Peserta LDKS', 'STUDENT', '001/MTs-241/SDIS/IX/2026', 'Isi', $1, $2)
         RETURNING id",
    )
    .bind(act_uuid)
    .bind(ids.manage_user)
    .fetch_one(&pool)
    .await?;

    verify_detail_patch_and_cleanup(
        &app,
        &storage,
        &ids,
        &act_id,
        letter_id,
        (&pdf_doc_id, &pdf_att_id, &png_att_id),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn activities_allows_over_1mb_upload_while_json_stays_capped(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_defaults(&mock, &ids).await;
    let storage = Arc::new(SpyStorage::default());
    let app = make_app(pool, &mock.uri(), storage)?;

    let act_id = create_sample_activity(&app, &ids).await?;
    let mut big_pdf = b"%PDF-1.7\n".to_vec();
    big_pdf.resize(1_500_000, b'A');
    let (up_st, _) = send_doc_upload(
        &app,
        DocUploadReq {
            activity_id: &act_id,
            bearer: "tok-manage",
            doc_type: "LPJ",
            title: "LPJ Lengkap",
            notes: None,
            sort_order: None,
            file_name: "lpj.pdf",
            content_type: "application/pdf",
            file_bytes: &big_pdf,
        },
    )
    .await?;
    assert_eq!(up_st, StatusCode::CREATED);

    let (json_st, _) = send_json(
        &app,
        Method::POST,
        "/counseling-activities",
        Some("tok-manage"),
        Some(json!({
            "title": "Over 1 MiB",
            "category": "OTHER",
            "startDate": "2026-09-10",
            "endDate": "2026-09-10",
            "summary": "x".repeat(1_200_000)
        })),
    )
    .await?;
    assert_eq!(json_st, StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn activities_patch_clears_pic_and_rejects_bad_dates(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_defaults(&mock, &ids).await;
    let storage = Arc::new(SpyStorage::default());
    let app = make_app(pool, &mock.uri(), storage)?;

    let act_id = create_sample_activity(&app, &ids).await?;
    let (bad_date_st, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-activities/{act_id}"),
        Some("tok-manage"),
        Some(json!({ "endDate": "2026-09-01" })),
    )
    .await?;
    assert_eq!(bad_date_st, StatusCode::BAD_REQUEST);

    let (clear_pic_st, cleared) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-activities/{act_id}"),
        Some("tok-manage"),
        Some(json!({ "picUserId": null })),
    )
    .await?;
    assert_eq!(clear_pic_st, StatusCode::OK);
    assert!(cleared["data"]["picUserId"].is_null());
    assert!(cleared["data"]["picNameSnapshot"].is_null());
    Ok(())
}
