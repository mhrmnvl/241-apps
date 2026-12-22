use std::collections::HashMap;
use std::sync::Arc;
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
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct InMemoryStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
}

#[async_trait]
impl ObjectStoragePort for InMemoryStorage {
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
            .ok_or_else(|| AppError::not_found("missing object"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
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
            Duration::from_secs(60),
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

#[sqlx::test(migrations = "./migrations")]
async fn attachment_content_enforces_module_and_linked_letter_permissions(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let png_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x2A];
    let att_id = Uuid::new_v4();
    let key = format!("counseling/incidents/{att_id}.png");
    storage.put(&key, png_bytes.clone(), "image/png").await?;

    let uploader = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO counseling_attachments (id, owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id)
         VALUES ($1, 'INCIDENT', $2, 'foto-bukti.png', 'image/png', $3, $4, $5)",
    )
    .bind(att_id)
    .bind(&key)
    .bind(i64::try_from(png_bytes.len())?)
    .bind("b".repeat(64))
    .bind(uploader)
    .execute(&pool)
    .await?;

    let unlinked_id = Uuid::new_v4();
    let unlinked_key = format!("counseling/incidents/{unlinked_id}.png");
    storage
        .put(&unlinked_key, png_bytes.clone(), "image/png")
        .await?;
    sqlx::query(
        "INSERT INTO counseling_attachments (id, owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id)
         VALUES ($1, 'INCIDENT', $2, 'rahasia.png', 'image/png', $3, $4, $5)",
    )
    .bind(unlinked_id)
    .bind(&unlinked_key)
    .bind(i64::try_from(png_bytes.len())?)
    .bind("c".repeat(64))
    .bind(uploader)
    .execute(&pool)
    .await?;

    let letter_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id)
         VALUES ('PARENT_SUMMONS', 2026, '2026-08-10', 'Bandung', 'Panggilan', 'STUDENT', 'Isi', $1)
         RETURNING id",
    )
    .bind(uploader)
    .fetch_one(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO counseling_letter_attachments (letter_id, attachment_id, label)
         VALUES ($1, $2, 'Lampiran')",
    )
    .bind(letter_id)
    .bind(att_id)
    .execute(&pool)
    .await?;

    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        "tok-none",
        Uuid::new_v4(),
        &["counseling-ethics.read"],
    )
    .await;
    mount_identity(
        &mock,
        "tok-incident",
        Uuid::new_v4(),
        &["counseling-incidents.read"],
    )
    .await;
    mount_identity(
        &mock,
        "tok-letter",
        Uuid::new_v4(),
        &["counseling-letters.read"],
    )
    .await;

    let app = make_app(pool, &mock.uri(), storage)?;

    let forbidden = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{att_id}/content"))
                .header("authorization", "Bearer tok-none")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let ok_incident = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{att_id}/content"))
                .header("authorization", "Bearer tok-incident")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(ok_incident.status(), StatusCode::OK);
    assert_eq!(
        ok_incident
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        ok_incident
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert_eq!(
        ok_incident
            .headers()
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some("inline; filename=\"foto-bukti.png\"")
    );
    let body = to_bytes(ok_incident.into_body(), 1024 * 1024).await?;
    assert_eq!(body.as_ref(), png_bytes.as_slice());

    let letter_inline_resp = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{att_id}/content"))
                .header("authorization", "Bearer tok-letter")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(letter_inline_resp.status(), StatusCode::OK);
    assert_eq!(
        letter_inline_resp
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );

    let download_resp = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/counseling-attachments/{att_id}/content?download=true"
            ))
            .header("authorization", "Bearer tok-letter")
            .body(Body::empty())?,
        )
        .await?;
    assert_eq!(download_resp.status(), StatusCode::OK);
    assert_eq!(
        download_resp
            .headers()
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"foto-bukti.png\"")
    );

    let unlinked_forbidden = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{unlinked_id}/content"))
                .header("authorization", "Bearer tok-letter")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(unlinked_forbidden.status(), StatusCode::FORBIDDEN);

    let missing_not_found = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/counseling-attachments/{}/content",
                Uuid::new_v4()
            ))
            .header("authorization", "Bearer tok-incident")
            .body(Body::empty())?,
        )
        .await?;
    assert_eq!(missing_not_found.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attachment_content_rejects_soft_deleted_letter_and_forces_attachment_for_office_docs(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let uploader = Uuid::new_v4();

    let linked_id = Uuid::new_v4();
    let linked_key = format!("counseling/incidents/{linked_id}.png");
    let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];
    storage.put(&linked_key, png.clone(), "image/png").await?;
    sqlx::query(
        "INSERT INTO counseling_attachments (id, owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id)
         VALUES ($1, 'INCIDENT', $2, 'deleted-letter-link.png', 'image/png', $3, $4, $5)",
    )
    .bind(linked_id)
    .bind(&linked_key)
    .bind(i64::try_from(png.len())?)
    .bind("d".repeat(64))
    .bind(uploader)
    .execute(&pool)
    .await?;

    let soft_letter_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id, deleted_at)
         VALUES ('PARENT_SUMMONS', 2026, '2026-08-10', 'Bandung', 'Soft Deleted', 'STUDENT', 'Isi', $1, now())
         RETURNING id",
    )
    .bind(uploader)
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO counseling_letter_attachments (letter_id, attachment_id, label)
         VALUES ($1, $2, 'Lampiran')",
    )
    .bind(soft_letter_id)
    .bind(linked_id)
    .execute(&pool)
    .await?;

    let docx_id = Uuid::new_v4();
    let docx_key = format!("counseling/activities/{docx_id}.docx");
    let docx_mime = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    storage
        .put(&docx_key, b"PK\x03\x04docx".to_vec(), docx_mime)
        .await?;
    sqlx::query(
        "INSERT INTO counseling_attachments (id, owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id)
         VALUES ($1, 'ACTIVITY', $2, 'proposal.docx', $3, 8, $4, $5)",
    )
    .bind(docx_id)
    .bind(&docx_key)
    .bind(docx_mime)
    .bind("e".repeat(64))
    .bind(uploader)
    .execute(&pool)
    .await?;

    let xlsx_id = Uuid::new_v4();
    let xlsx_key = format!("counseling/activities/{xlsx_id}.xlsx");
    let xlsx_mime = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    storage
        .put(&xlsx_key, b"PK\x03\x04xlsx".to_vec(), xlsx_mime)
        .await?;
    sqlx::query(
        "INSERT INTO counseling_attachments (id, owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id)
         VALUES ($1, 'ACTIVITY', $2, 'rekap.xlsx', $3, 8, $4, $5)",
    )
    .bind(xlsx_id)
    .bind(&xlsx_key)
    .bind(xlsx_mime)
    .bind("f".repeat(64))
    .bind(uploader)
    .execute(&pool)
    .await?;

    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        "tok-letter",
        Uuid::new_v4(),
        &["counseling-letters.read"],
    )
    .await;
    mount_identity(
        &mock,
        "tok-activity",
        Uuid::new_v4(),
        &["counseling-activities.read"],
    )
    .await;

    let app = make_app(pool, &mock.uri(), storage)?;

    let soft_deleted_forbidden = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{linked_id}/content"))
                .header("authorization", "Bearer tok-letter")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(soft_deleted_forbidden.status(), StatusCode::FORBIDDEN);

    let docx_resp = app
        .clone()
        .oneshot(
            Request::get(format!("/counseling-attachments/{docx_id}/content"))
                .header("authorization", "Bearer tok-activity")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(docx_resp.status(), StatusCode::OK);
    assert_eq!(
        docx_resp
            .headers()
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"proposal.docx\"")
    );

    let xlsx_resp = app
        .oneshot(
            Request::get(format!("/counseling-attachments/{xlsx_id}/content"))
                .header("authorization", "Bearer tok-activity")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(xlsx_resp.status(), StatusCode::OK);
    assert_eq!(
        xlsx_resp
            .headers()
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"rekap.xlsx\"")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn ethics_crud_enforces_permissions_and_emits_audit_logs(pool: PgPool) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        "tok-read",
        Uuid::new_v4(),
        &["counseling-ethics.read"],
    )
    .await;
    mount_identity(
        &mock,
        "tok-manage",
        Uuid::new_v4(),
        &["counseling-ethics.read", "counseling-ethics.manage"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .expect(5)
        .mount(&mock)
        .await;

    let app = make_app(pool.clone(), &mock.uri(), storage)?;

    let (post_403, _) = send_json(
        &app,
        Method::POST,
        "/counseling-ethics",
        "tok-read",
        Some(json!({
            "code": "ET-101",
            "article": "Pasal 5",
            "title": "Membawa HP",
            "description": "Membawa perangkat tanpa izin",
            "severity": "MODERATE",
            "points": 20
        })),
    )
    .await?;
    assert_eq!(post_403, StatusCode::FORBIDDEN);

    let (post_201, created) = send_json(
        &app,
        Method::POST,
        "/counseling-ethics",
        "tok-manage",
        Some(json!({
            "code": " ET-101 ",
            "article": "Pasal 5",
            "title": "Membawa HP",
            "description": "Membawa perangkat tanpa izin",
            "severity": "MODERATE",
            "points": 20,
            "defaultSanction": "Penyitaan sementara"
        })),
    )
    .await?;
    assert_eq!(post_201, StatusCode::CREATED);
    let rule_id = created["data"]["id"].as_str().ok_or("missing created id")?;
    assert_eq!(created["data"]["code"], "ET-101");

    let (patch_403, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-read",
        Some(json!({ "points": 25 })),
    )
    .await?;
    assert_eq!(patch_403, StatusCode::FORBIDDEN);

    let (del_403, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(del_403, StatusCode::FORBIDDEN);

    let (list_200, listed) = send_json(
        &app,
        Method::GET,
        "/counseling-ethics?severity=MODERATE&isActive=true&search=HP",
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(list_200, StatusCode::OK);
    assert_eq!(listed["meta"]["total"], 1);

    let (get_200, fetched) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(get_200, StatusCode::OK);
    assert_eq!(fetched["data"]["defaultSanction"], "Penyitaan sementara");

    let (patch_keep_200, kept) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-manage",
        Some(json!({ "points": 25 })),
    )
    .await?;
    assert_eq!(patch_keep_200, StatusCode::OK);
    assert_eq!(kept["data"]["points"], 25);
    assert_eq!(kept["data"]["defaultSanction"], "Penyitaan sementara");

    let (patch_200, updated) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-manage",
        Some(json!({ "points": 30, "defaultSanction": null })),
    )
    .await?;
    assert_eq!(patch_200, StatusCode::OK);
    assert_eq!(updated["data"]["points"], 30);
    assert!(updated["data"]["defaultSanction"].is_null());

    let (second_201, second) = send_json(
        &app,
        Method::POST,
        "/counseling-ethics",
        "tok-manage",
        Some(json!({
            "code": "ET-102",
            "article": "Pasal 6",
            "title": "Merokok",
            "description": "Merokok di area madrasah",
            "severity": "SEVERE",
            "points": 50
        })),
    )
    .await?;
    assert_eq!(second_201, StatusCode::CREATED);
    let second_id = second["data"]["id"].as_str().ok_or("missing second id")?;

    let (patch_dup_409, dup_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-ethics/{second_id}"),
        "tok-manage",
        Some(json!({ "code": "ET-101" })),
    )
    .await?;
    assert_eq!(patch_dup_409, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "DUPLICATE_RECORD");

    let (del_200, deleted) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-manage",
        None,
    )
    .await?;
    assert_eq!(del_200, StatusCode::OK);
    assert_eq!(deleted["data"], true);

    let (get_404, _) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-ethics/{rule_id}"),
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(get_404, StatusCode::NOT_FOUND);

    let missing_id = Uuid::new_v4();
    for target_id in [rule_id.to_owned(), missing_id.to_string()] {
        let (patch_404, _) = send_json(
            &app,
            Method::PATCH,
            &format!("/counseling-ethics/{target_id}"),
            "tok-manage",
            Some(json!({ "points": 15 })),
        )
        .await?;
        assert_eq!(patch_404, StatusCode::NOT_FOUND);

        let (del_404, _) = send_json(
            &app,
            Method::DELETE,
            &format!("/counseling-ethics/{target_id}"),
            "tok-manage",
            None,
        )
        .await?;
        assert_eq!(del_404, StatusCode::NOT_FOUND);
    }
    for (code, title) in [("ET-201", "Baju_olahraga"), ("ET-202", "Baju batik")] {
        sqlx::query("INSERT INTO ethics_rules (code, article, title, description, severity, points) VALUES ($1, 'Pasal 9', $2, 'Seragam', 'LIGHT', 1)")
            .bind(code)
            .bind(title)
            .execute(&pool)
            .await?;
    }
    let (search_200, matched) = send_json(
        &app,
        Method::GET,
        "/counseling-ethics?search=_",
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(search_200, StatusCode::OK);
    assert_eq!(matched["meta"]["total"], 1);
    assert_eq!(matched["data"][0]["title"], "Baju_olahraga");

    Ok(())
}
