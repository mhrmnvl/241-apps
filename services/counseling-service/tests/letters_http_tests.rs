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
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum RoleSlotJson {
    Principal,
    StudentAffairs,
    Counselor,
    Other,
}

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
    staff_user: Uuid,
    settings_user: Uuid,
    student_a: Uuid,
    student_a_user: Uuid,
    student_b: Uuid,
    student_b_user: Uuid,
    classroom_a: Uuid,
    classroom_b: Uuid,
    semester_id: Uuid,
}

impl TestIds {
    fn generate() -> Self {
        Self {
            read_user: Uuid::new_v4(),
            staff_user: Uuid::new_v4(),
            settings_user: Uuid::new_v4(),
            student_a: Uuid::new_v4(),
            student_a_user: Uuid::new_v4(),
            student_b: Uuid::new_v4(),
            student_b_user: Uuid::new_v4(),
            classroom_a: Uuid::new_v4(),
            classroom_b: Uuid::new_v4(),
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

async fn mount_tokens(server: &MockServer, ids: &TestIds) {
    mount_identity(
        server,
        "tok-read",
        ids.read_user,
        &["counseling-letters.read"],
    )
    .await;
    mount_identity(
        server,
        "tok-settings",
        ids.settings_user,
        &["counseling-letters.read", "counseling-letters.settings"],
    )
    .await;
    mount_identity(
        server,
        "tok-staff",
        ids.staff_user,
        &[
            "counseling-letters.read",
            "counseling-letters.create",
            "counseling-letters.update",
            "counseling-letters.delete",
            "counseling-letters.issue",
            "counseling-letters.void",
            "counseling-letters.settings",
            "counseling-incidents.create",
            "counseling-incidents.update",
            "counseling-incidents.delete",
        ],
    )
    .await;
}

async fn mount_student_mocks(server: &MockServer, ids: &TestIds) {
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": ids.student_a, "userId": ids.student_a_user, "nis": "2026001", "activeClassroomId": ids.classroom_a },
                { "id": ids.student_b, "userId": ids.student_b_user, "nis": "2026002", "activeClassroomId": ids.classroom_b }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/personal-data/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": ids.student_a, "userId": ids.student_a_user, "father": { "name": "H. Ridwan", "occupation": "Wiraswasta" } },
                { "id": ids.student_b, "userId": ids.student_b_user, "mother": { "name": "Ibu Aminah", "occupation": "Guru" } }
            ]
        })))
        .mount(server)
        .await;
}

async fn mount_academic_profile_mocks(server: &MockServer, ids: &TestIds) {
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": ids.classroom_a, "code": "7A", "name": "VII-A", "displayName": "VII-A", "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4() },
                { "id": ids.classroom_b, "code": "8B", "name": "VIII-B", "displayName": "VIII-B", "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4() }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": ids.semester_id, "academicYearId": Uuid::new_v4(), "academicYearName": "2026/2027", "typeCode": "ODD", "typeName": "Ganjil", "isActive": true }
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": ids.student_a_user, "username": "user", "isActive": true, "name": "Ahmad Fauzi" },
                { "userId": ids.student_b_user, "username": "user", "isActive": true, "name": "Zaid Al-Farisi" },
                { "userId": ids.staff_user, "username": "user", "isActive": true, "name": "Ustadz Hasan" }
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

async fn mount_school(server: &MockServer) {
    let school = json!({ "name": "MTs Persis 241 Al-Ikhlash", "address": "Jl. Lama No. 1, Garut" });
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": school })))
        .mount(server)
        .await;
}

async fn mount_all_defaults(server: &MockServer, ids: &TestIds) {
    mount_tokens(server, ids).await;
    mount_student_mocks(server, ids).await;
    mount_academic_profile_mocks(server, ids).await;
    mount_school(server).await;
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
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn send_multipart(
    app: &Router,
    uri: &str,
    bearer: &str,
    file_name: &str,
    content_type: &str,
    file_bytes: &[u8],
    extra_fields: &[(&str, &str)],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----counseling-letter-boundary-1";
    let mut body = Vec::new();
    for (k, v) in extra_fields {
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n")
                .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(file_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

fn png_sample(tag: u8) -> Vec<u8> {
    vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, tag]
}

async fn create_warning_draft(
    app: &Router,
    student_id: Uuid,
    level: i16,
    letter_date: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, res) = send_json(
        app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "WARNING_LETTER",
            "letterDate": letter_date,
            "subject": format!("Surat Peringatan {level}"),
            "subjectKind": "STUDENT",
            "studentId": student_id,
            "details": {
                "type": "WARNING_LETTER",
                "warningLevel": level,
                "ethicsArticle": "Pasal 8 ayat 9",
                "ethicsDescription": "Pelanggaran tata tertib"
            },
            "bodyText": "Dengan ini disampaikan surat peringatan."
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(res)
}

async fn verify_counter_floor_rejects_and_bumps(app: &Router) -> TestResult {
    let (bad_floor_409, floor_body) = send_json(
        app,
        Method::PUT,
        "/counseling-letter-settings/counters",
        "tok-settings",
        Some(json!({ "letterType": "WARNING_LETTER", "year": 2026, "lastNumber": 4 })),
    )
    .await?;
    assert_eq!(bad_floor_409, StatusCode::CONFLICT);
    assert_eq!(floor_body["code"], "COUNTER_BELOW_ISSUED");

    let (bump_200, bumped) = send_json(
        app,
        Method::PUT,
        "/counseling-letter-settings/counters",
        "tok-settings",
        Some(json!({ "letterType": "WARNING_LETTER", "year": 2026, "lastNumber": 20 })),
    )
    .await?;
    assert_eq!(bump_200, StatusCode::OK);
    assert_eq!(bumped["data"]["lastNumber"], 20);
    assert_eq!(bumped["data"]["maxIssuedSequence"], 5);
    Ok(())
}

async fn verify_counter_floor_and_next_issue(app: &Router, student_id: Uuid) -> TestResult {
    verify_counter_floor_rejects_and_bumps(app).await?;
    let extra = create_warning_draft(app, student_id, 2, "2026-08-11").await?;
    let extra_id = extra["data"]["id"].as_str().ok_or("missing extra id")?;
    let (issued_200, issued_extra) = send_json(
        app,
        Method::POST,
        &format!("/counseling-letters/{extra_id}/issue"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(issued_200, StatusCode::OK);
    assert_eq!(issued_extra["data"]["sequenceNumber"], 21);
    assert_eq!(
        issued_extra["data"]["letterNumber"],
        "021/MTs-241/SP/VIII/2026"
    );

    let (counters_200, counters) = send_json(
        app,
        Method::GET,
        "/counseling-letter-settings/counters?year=2026",
        "tok-settings",
        None,
    )
    .await?;
    assert_eq!(counters_200, StatusCode::OK);
    assert_eq!(
        counters["data"].as_array().ok_or("missing counters")?.len(),
        5
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_issue_assigns_unique_numbers_and_counters_reject_floor_below_issued(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage)?;

    let mut draft_ids = Vec::new();
    for idx in 1..=5 {
        let level = if idx % 3 == 0 { 3 } else { 1 };
        let created = create_warning_draft(&app, ids.student_a, level, "2026-08-10").await?;
        draft_ids.push(
            created["data"]["id"]
                .as_str()
                .ok_or("missing id")?
                .to_owned(),
        );
    }
    let urls: Vec<String> = draft_ids
        .iter()
        .map(|id| format!("/counseling-letters/{id}/issue"))
        .collect();
    let (r0, r1, r2, r3, r4) = tokio::join!(
        send_json(&app, Method::POST, &urls[0], "tok-staff", None),
        send_json(&app, Method::POST, &urls[1], "tok-staff", None),
        send_json(&app, Method::POST, &urls[2], "tok-staff", None),
        send_json(&app, Method::POST, &urls[3], "tok-staff", None),
        send_json(&app, Method::POST, &urls[4], "tok-staff", None),
    );
    let mut seqs = Vec::new();
    let mut nums = Vec::new();
    for res in [r0?, r1?, r2?, r3?, r4?] {
        assert_eq!(res.0, StatusCode::OK);
        seqs.push(
            res.1["data"]["sequenceNumber"]
                .as_i64()
                .ok_or("missing seq")?,
        );
        nums.push(
            res.1["data"]["letterNumber"]
                .as_str()
                .ok_or("missing num")?
                .to_owned(),
        );
    }
    seqs.sort_unstable();
    nums.sort();
    assert_eq!(seqs, vec![1, 2, 3, 4, 5]);
    assert_eq!(
        nums,
        vec![
            "001/MTs-241/SP/VIII/2026",
            "002/MTs-241/SP/VIII/2026",
            "003/MTs-241/SP/VIII/2026",
            "004/MTs-241/SP/VIII/2026",
            "005/MTs-241/SP/VIII/2026",
        ]
    );
    verify_counter_floor_and_next_issue(&app, ids.student_a).await
}

async fn seed_incident_with_evidence(
    app: &Router,
    student_id: Uuid,
    file_name: &str,
    tag: u8,
) -> Result<(String, String, String), Box<dyn std::error::Error>> {
    let (inc_201, inc) = send_json(
        app,
        Method::POST,
        "/counseling-incidents",
        "tok-staff",
        Some(json!({
            "kind": "VIOLATION",
            "studentId": student_id,
            "occurredOn": "2026-08-10",
            "summary": "Insiden uji"
        })),
    )
    .await?;
    assert_eq!(inc_201, StatusCode::CREATED);
    let inc_id = inc["data"]["id"]
        .as_str()
        .ok_or("missing inc id")?
        .to_owned();
    let (ev_201, ev) = send_multipart(
        app,
        &format!("/counseling-incidents/{inc_id}/evidences"),
        "tok-staff",
        file_name,
        "image/png",
        &png_sample(tag),
        &[("caption", "Bukti A")],
    )
    .await?;
    assert_eq!(ev_201, StatusCode::CREATED);
    let ev_id = ev["data"]["id"].as_str().ok_or("missing ev id")?.to_owned();
    let att_id = ev["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing att id")?
        .to_owned();
    Ok((inc_id, ev_id, att_id))
}

#[sqlx::test(migrations = "./migrations")]
async fn link_evidence_enforces_student_scope_streams_for_letter_reader_and_retains_on_evidence_delete(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage.clone())?;

    let (inc_a_id, ev_a_id, att_a_id) =
        seed_incident_with_evidence(&app, ids.student_a, "bukti-a.png", 1).await?;
    let (_, ev_b_id, _) =
        seed_incident_with_evidence(&app, ids.student_b, "bukti-b.png", 2).await?;
    let letter_a = create_warning_draft(&app, ids.student_a, 1, "2026-08-12").await?;
    let letter_a_id = letter_a["data"]["id"].as_str().ok_or("missing letter a")?;

    let (cross_400, cross_body) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-letters/{letter_a_id}/attachments/link-evidence"),
        "tok-staff",
        Some(json!({ "incidentEvidenceId": ev_b_id })),
    )
    .await?;
    assert_eq!(cross_400, StatusCode::BAD_REQUEST);
    assert_eq!(cross_body["code"], "CROSS_STUDENT_EVIDENCE");

    let s3_before = storage.len().await;
    let (link_201, linked) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-letters/{letter_a_id}/attachments/link-evidence"),
        "tok-staff",
        Some(json!({ "incidentEvidenceId": ev_a_id, "includeInPrint": true, "sortOrder": 1 })),
    )
    .await?;
    assert_eq!(link_201, StatusCode::CREATED);
    assert_eq!(linked["data"]["label"], "Bukti A");
    assert_eq!(storage.len().await, s3_before);

    let (del_ev_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-incidents/{inc_a_id}/evidences/{ev_a_id}"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(del_ev_200, StatusCode::NO_CONTENT);
    assert_eq!(storage.len().await, s3_before);

    let req = Request::builder()
        .method(Method::GET)
        .uri(format!("/counseling-attachments/{att_a_id}/content"))
        .header("authorization", "Bearer tok-read")
        .body(Body::empty())?;
    let stream_resp = app.clone().oneshot(req).await?;
    assert_eq!(stream_resp.status(), StatusCode::OK);
    let stream_bytes = to_bytes(stream_resp.into_body(), 1024 * 1024).await?;
    assert_eq!(stream_bytes.as_ref(), png_sample(1).as_slice());
    Ok(())
}

async fn mutate_settings_and_signers_after_issue(
    app: &Router,
    storage: &SpyStorage,
    logo1_id: &str,
    signer1_id: &str,
) -> TestResult {
    let (upd_200, _) = send_json(
        app,
        Method::PUT,
        "/counseling-letter-settings",
        "tok-settings",
        Some(json!({
            "institutionCode": "MTs-999",
            "academicYearCode": "27.28",
            "numberPattern": "{seq}/{inst}/{code}/{romanMonth}/{year}",
            "defaultCity": "Garut",
            "arabicInstitutionName": "المدرسة",
            "institutionTitle": "JUDUL BARU",
            "addressLines": "Alamat Baru",
            "closingMottoArabic": "الشعار"
        })),
    )
    .await?;
    assert_eq!(upd_200, StatusCode::OK);

    let (logo2_200, s2) = send_multipart(
        app,
        "/counseling-letter-settings/assets/LOGO",
        "tok-settings",
        "logo-2.png",
        "image/png",
        &png_sample(20),
        &[],
    )
    .await?;
    assert_eq!(logo2_200, StatusCode::OK);
    assert_ne!(s2["data"]["logoAttachmentId"], logo1_id);
    assert!(
        storage
            .contains(&format!("counseling/letterhead/{logo1_id}.png"))
            .await
    );

    let (signer_patch_200, _) = send_json(
        app,
        Method::PATCH,
        &format!("/counseling-signers/{signer1_id}"),
        "tok-settings",
        Some(json!({ "name": "Nama Baru Setelah Terbit" })),
    )
    .await?;
    assert_eq!(signer_patch_200, StatusCode::OK);
    Ok(())
}

async fn setup_logo_and_principal(
    app: &Router,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let (logo1_200, s1) = send_multipart(
        app,
        "/counseling-letter-settings/assets/LOGO",
        "tok-settings",
        "logo-1.png",
        "image/png",
        &png_sample(10),
        &[],
    )
    .await?;
    assert_eq!(logo1_200, StatusCode::OK);
    let logo1_id = s1["data"]["logoAttachmentId"]
        .as_str()
        .ok_or("missing logo1")?
        .to_owned();
    let (signer_201, sig1) = send_json(
        app,
        Method::POST,
        "/counseling-signers",
        "tok-settings",
        Some(json!({
            "name": "K.H. Ahmad",
            "title": "Kepala Madrasah",
            "nip": "19700101",
            "roleSlot": RoleSlotJson::Principal,
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(signer_201, StatusCode::CREATED);
    let signer1_id = sig1["data"]["id"]
        .as_str()
        .ok_or("missing signer1")?
        .to_owned();
    Ok((logo1_id, signer1_id))
}

#[sqlx::test(migrations = "./migrations")]
async fn multi_student_dispensation_and_frozen_snapshots_work(pool: PgPool) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage.clone())?;

    let (logo1_id, signer1_id) = setup_logo_and_principal(&app).await?;
    let (disp_201, disp) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "DISPENSATION",
            "letterDate": "2026-09-01",
            "subject": "Dispensasi Lomba",
            "subjectKind": "STUDENT",
            "subjects": [
                { "studentId": ids.student_a },
                { "studentId": ids.student_b, "classOrRole": "Ketua Tim" }
            ],
            "details": {
                "type": "DISPENSATION",
                "activityName": "POSPEDA",
                "startDate": "2026-09-02",
                "endDate": "2026-09-03",
                "reason": "Mengikuti lomba pidato"
            },
            "bodyText": "Mohon izin dispensasi."
        })),
    )
    .await?;
    assert_eq!(disp_201, StatusCode::CREATED);
    assert_eq!(disp["data"]["subjects"].as_array().map(Vec::len), Some(2));
    assert!(disp["data"]["studentId"].is_null());
    let disp_id = disp["data"]["id"].as_str().ok_or("missing disp id")?;

    let (by_b_200, by_b) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-letters?studentId={}", ids.student_b),
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(by_b_200, StatusCode::OK);
    assert_eq!(by_b["meta"]["total"], 1);
    assert_eq!(by_b["data"][0]["id"], disp_id);

    let (issued_200, issued) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-letters/{disp_id}/issue"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(issued_200, StatusCode::OK);
    assert_eq!(issued["data"]["letterNumber"], "001/MTs-241/SDIS/IX/2026");
    assert_eq!(issued["data"]["letterhead"]["logoAttachmentId"], logo1_id);
    let letterhead = &issued["data"]["letterhead"];
    assert_eq!(letterhead["addressLines"], "Jl. Lama No. 1, Garut");
    assert_eq!(issued["data"]["signers"][0]["name"], "K.H. Ahmad");

    mutate_settings_and_signers_after_issue(&app, &storage, &logo1_id, &signer1_id).await?;
    let (get_200, fetched) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-letters/{disp_id}"),
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(get_200, StatusCode::OK);
    assert_eq!(
        fetched["data"]["letterhead"]["institutionTitle"],
        "MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH"
    );
    assert_eq!(fetched["data"]["letterhead"]["logoAttachmentId"], logo1_id);
    assert_eq!(fetched["data"]["signers"][0]["name"], "K.H. Ahmad");
    Ok(())
}

async fn verify_spoof_asset_rejected(app: &Router) -> TestResult {
    let (bad_spoof_400, spoof_body) = send_multipart(
        app,
        "/counseling-letter-settings/assets/STAMP",
        "tok-settings",
        "stamp.jpg",
        "image/jpeg",
        b"<html>not-an-image</html>",
        &[],
    )
    .await?;
    assert_eq!(bad_spoof_400, StatusCode::BAD_REQUEST);
    assert_eq!(spoof_body["code"], "INVALID_FILE_TYPE");
    Ok(())
}

async fn verify_signer_default_switch_and_spoof_reject(app: &Router) -> TestResult {
    verify_spoof_asset_rejected(app).await?;
    let (sig1_201, sig1) = send_json(
        app,
        Method::POST,
        "/counseling-signers",
        "tok-settings",
        Some(json!({
            "name": "Guru BK 1",
            "title": "Guru BK",
            "roleSlot": RoleSlotJson::Counselor,
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(sig1_201, StatusCode::CREATED);
    let sig1_id = sig1["data"]["id"].as_str().ok_or("missing sig1")?;

    let (sig2_201, sig2) = send_json(
        app,
        Method::POST,
        "/counseling-signers",
        "tok-settings",
        Some(json!({
            "name": "Guru BK 2",
            "title": "Koordinator BK",
            "roleSlot": RoleSlotJson::Counselor,
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(sig2_201, StatusCode::CREATED);
    assert_eq!(sig2["data"]["isDefault"], true);

    let (signers_200, signers_list) =
        send_json(app, Method::GET, "/counseling-signers", "tok-read", None).await?;
    assert_eq!(signers_200, StatusCode::OK);
    let sig1_after = signers_list["data"]
        .as_array()
        .ok_or("signers array")?
        .iter()
        .find(|s| s["id"] == sig1_id)
        .ok_or("missing sig1")?;
    assert_eq!(sig1_after["isDefault"], false);
    Ok(())
}

async fn verify_issued_mutation_guards_and_archive(
    app: &Router,
    letter_id: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let (issue_200, issued) = send_json(
        app,
        Method::POST,
        &format!("/counseling-letters/{letter_id}/issue"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(issue_200, StatusCode::OK);
    assert_eq!(issued["data"]["status"], "ISSUED");
    let issued_num = issued["data"]["letterNumber"]
        .as_str()
        .ok_or("missing number")?
        .to_owned();

    let (patch_issued_409, _) = send_json(
        app,
        Method::PATCH,
        &format!("/counseling-letters/{letter_id}"),
        "tok-staff",
        Some(json!({ "subject": "Edit Terlarang" })),
    )
    .await?;
    assert_eq!(patch_issued_409, StatusCode::CONFLICT);
    let (del_issued_409, _) = send_json(
        app,
        Method::DELETE,
        &format!("/counseling-letters/{letter_id}"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(del_issued_409, StatusCode::CONFLICT);
    Ok(issued_num)
}

async fn verify_archive_and_void_lifecycle(
    app: &Router,
    letter_id: &str,
    issued_num: &str,
) -> TestResult {
    let (arch_200, archived) = send_multipart(
        app,
        &format!("/counseling-letters/{letter_id}/signed-archive"),
        "tok-staff",
        "scan-ttd.pdf",
        "application/pdf",
        b"%PDF-1.7\n1 0 obj",
        &[],
    )
    .await?;
    assert_eq!(arch_200, StatusCode::OK);
    assert_eq!(archived["data"]["status"], "SIGNED_ARCHIVED");
    assert!(archived["data"]["signedArchive"]["id"].is_string());

    let (void_400, _) = send_json(
        app,
        Method::POST,
        &format!("/counseling-letters/{letter_id}/void"),
        "tok-staff",
        Some(json!({ "voidReason": "   " })),
    )
    .await?;
    assert_eq!(void_400, StatusCode::BAD_REQUEST);

    let (void_200, voided) = send_json(
        app,
        Method::POST,
        &format!("/counseling-letters/{letter_id}/void"),
        "tok-staff",
        Some(json!({ "voidReason": "Salah tanggal pertemuan" })),
    )
    .await?;
    assert_eq!(void_200, StatusCode::OK);
    assert_eq!(voided["data"]["status"], "VOIDED");
    assert_eq!(voided["data"]["letterNumber"], issued_num);
    assert_eq!(voided["data"]["voidReason"], "Salah tanggal pertemuan");

    let (rearchive_409, _) = send_multipart(
        app,
        &format!("/counseling-letters/{letter_id}/signed-archive"),
        "tok-staff",
        "scan2.pdf",
        "application/pdf",
        b"%PDF-1.7\n1 0 obj",
        &[],
    )
    .await?;
    assert_eq!(rearchive_409, StatusCode::CONFLICT);
    Ok(())
}

async fn verify_issued_archive_and_void_lifecycle(app: &Router, letter_id: &str) -> TestResult {
    let issued_num = verify_issued_mutation_guards_and_archive(app, letter_id).await?;
    verify_archive_and_void_lifecycle(app, letter_id, &issued_num).await
}

#[sqlx::test(migrations = "./migrations")]
async fn letter_full_lifecycle_guards_and_settings_signers_work(pool: PgPool) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage)?;

    verify_signer_default_switch_and_spoof_reject(&app).await?;
    let (ps_201, ps) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "PARENT_SUMMONS",
            "letterDate": "2026-08-17",
            "subject": "Panggilan Orang Tua",
            "studentId": ids.student_a,
            "details": {
                "type": "PARENT_SUMMONS",
                "meetingDate": "2026-08-19",
                "meetingTime": "09.00 WIB",
                "meetingPlace": "Ruang BK",
                "purpose": "Konsultasi perkembangan siswa"
            },
            "bodyText": "Mengharap kehadiran Bapak/Ibu."
        })),
    )
    .await?;
    assert_eq!(ps_201, StatusCode::CREATED);
    assert_eq!(ps["data"]["parentName"], "H. Ridwan");
    assert_eq!(ps["data"]["details"]["meetingDay"], "Rabu");
    let letter_id = ps["data"]["id"].as_str().ok_or("missing letter id")?;

    let (up_201, up) = send_multipart(
        &app,
        &format!("/counseling-letters/{letter_id}/attachments/upload"),
        "tok-staff",
        "lampiran.pdf",
        "application/pdf",
        b"%PDF-1.7\n1 0 obj",
        &[
            ("label", "Surat Pernyataan Lama"),
            ("includeInPrint", "true"),
        ],
    )
    .await?;
    assert_eq!(up_201, StatusCode::CREATED);
    let entry_id = up["data"]["id"].as_str().ok_or("missing entry id")?;
    let (patch_att_200, patched_att) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-letters/{letter_id}/attachments/{entry_id}"),
        "tok-staff",
        Some(json!({ "label": "Lampiran Teredit", "includeInPrint": false })),
    )
    .await?;
    assert_eq!(patch_att_200, StatusCode::OK);
    assert_eq!(patched_att["data"]["label"], "Lampiran Teredit");
    assert_eq!(patched_att["data"]["includeInPrint"], false);

    verify_issued_archive_and_void_lifecycle(&app, letter_id).await?;
    let (forbid_403, _) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-read",
        Some(json!({
            "letterType": "ATTENDANCE_NOTICE",
            "letterDate": "2026-09-10",
            "subject": "Pemberitahuan",
            "studentId": ids.student_a,
            "details": {
                "type": "ATTENDANCE_NOTICE",
                "periodLabel": "Juli-Sep 2026",
                "academicYearLabel": "2026/2027",
                "attendancePercent": 80,
                "sickDays": 1,
                "excusedDays": 1,
                "absentDays": 2
            }
        })),
    )
    .await?;
    assert_eq!(forbid_403, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn letter_draft_edit_delete_external_dispensation_and_degraded_profile_work(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool.clone(), &mock.uri(), storage.clone())?;

    let (ext_201, ext) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "DISPENSATION",
            "letterDate": "2026-09-12",
            "subject": "Dispensasi Pembina",
            "subjectKind": "EXTERNAL_PERSON",
            "subjects": [{ "name": "Ustadz Farhan", "classOrRole": "Pembina", "institution": "Pesantren X" }],
            "details": {
                "type": "DISPENSATION",
                "activityName": "Musyawarah",
                "startDate": "2026-09-14",
                "endDate": "2026-09-15",
                "reason": "Pendampingan"
            }
        })),
    )
    .await?;
    assert_eq!(ext_201, StatusCode::CREATED);
    assert_eq!(ext["data"]["subjectKind"], "EXTERNAL_PERSON");
    let ext_id = ext["data"]["id"].as_str().ok_or("missing ext id")?;

    let (stmt_201, stmt) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "STATEMENT_LETTER",
            "letterDate": "2026-09-13",
            "subject": "Surat Pernyataan",
            "studentId": ids.student_a,
            "details": {
                "type": "STATEMENT_LETTER",
                "ethicsArticle": "Pasal 5",
                "ethicsDescription": "Kedisiplinan",
                "commitments": ["Tidak mengulangi pelanggaran"]
            }
        })),
    )
    .await?;
    assert_eq!(stmt_201, StatusCode::CREATED);
    assert_eq!(stmt["data"]["includeStudentSignature"], true);

    let (del_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-letters/{ext_id}"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(del_200, StatusCode::NO_CONTENT);

    let degraded = MockServer::start().await;
    mount_tokens(&degraded, &ids).await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&degraded)
        .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(&degraded)
        .await;
    let app_degraded = make_app(pool, &degraded.uri(), storage)?;
    let stmt_id = stmt["data"]["id"].as_str().ok_or("missing stmt id")?;
    let (patch_200, patched) = send_json(
        &app_degraded,
        Method::PATCH,
        &format!("/counseling-letters/{stmt_id}"),
        "tok-staff",
        Some(json!({ "subject": "Pernyataan Teredit" })),
    )
    .await?;
    assert_eq!(patch_200, StatusCode::OK);
    assert_eq!(patched["data"]["subject"], "Pernyataan Teredit");
    assert!(patched["data"]["createdByName"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn settings_get_and_signer_signature_preserved_after_issue_and_delete(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage.clone())?;

    let (set_200, settings) = send_json(
        &app,
        Method::GET,
        "/counseling-letter-settings",
        "tok-read",
        None,
    )
    .await?;
    assert_eq!(set_200, StatusCode::OK);
    assert_eq!(settings["data"]["institutionCode"], "MTs-241");

    let (sig_201, signer) = send_json(
        &app,
        Method::POST,
        "/counseling-signers",
        "tok-settings",
        Some(json!({
            "name": "Wakamad",
            "title": "Wakamad Kesantrian",
            "roleSlot": RoleSlotJson::StudentAffairs,
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(sig_201, StatusCode::CREATED);
    let signer_id = signer["data"]["id"].as_str().ok_or("missing signer")?;
    let (ttd_200, signed) = send_multipart(
        &app,
        &format!("/counseling-signers/{signer_id}/signature"),
        "tok-settings",
        "ttd.png",
        "image/png",
        &png_sample(33),
        &[],
    )
    .await?;
    assert_eq!(ttd_200, StatusCode::OK);
    let sig_att_id = signed["data"]["signatureAttachmentId"]
        .as_str()
        .ok_or("missing sig att")?
        .to_owned();
    let draft = create_warning_draft(&app, ids.student_a, 1, "2026-09-10").await?;
    let letter_id = draft["data"]["id"].as_str().ok_or("missing id")?;
    let (issued_200, _) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-letters/{letter_id}/issue"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(issued_200, StatusCode::OK);
    let (del_sig_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-signers/{signer_id}"),
        "tok-settings",
        None,
    )
    .await?;
    assert_eq!(del_sig_200, StatusCode::NO_CONTENT);
    assert!(
        storage
            .contains(&format!("counseling/signers/{sig_att_id}.png"))
            .await
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn letter_cross_incident_guard_and_delete_attachment_cleanup_work(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage.clone())?;

    let (inc_b_id, _, _) = seed_incident_with_evidence(&app, ids.student_b, "b.png", 9).await?;
    let (cross_400, cross_body) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "WARNING_LETTER",
            "letterDate": "2026-09-10",
            "subject": "SP Cross Student",
            "studentId": ids.student_a,
            "incidentId": inc_b_id,
            "details": {
                "type": "WARNING_LETTER",
                "warningLevel": 1,
                "ethicsArticle": "Pasal 1",
                "ethicsDescription": "Test"
            }
        })),
    )
    .await?;
    assert_eq!(cross_400, StatusCode::BAD_REQUEST);
    assert_eq!(cross_body["code"], "LETTER_INCIDENT_MISMATCH");

    let draft = create_warning_draft(&app, ids.student_a, 1, "2026-09-10").await?;
    let letter_id = draft["data"]["id"].as_str().ok_or("missing id")?;
    let (up_201, up) = send_multipart(
        &app,
        &format!("/counseling-letters/{letter_id}/attachments/upload"),
        "tok-staff",
        "temp.png",
        "image/png",
        &png_sample(44),
        &[],
    )
    .await?;
    assert_eq!(up_201, StatusCode::CREATED);
    let entry_id = up["data"]["id"].as_str().ok_or("missing entry")?;
    let up_att_id = up["data"]["attachment"]["id"]
        .as_str()
        .ok_or("missing up att")?;
    let (del_entry_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-letters/{letter_id}/attachments/{entry_id}"),
        "tok-staff",
        None,
    )
    .await?;
    assert_eq!(del_entry_200, StatusCode::NO_CONTENT);
    assert!(
        !storage
            .contains(&format!("counseling/letters/{up_att_id}.png"))
            .await
    );
    Ok(())
}

async fn create_dispensation_draft(
    app: &Router,
    subjects: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "DISPENSATION",
            "letterDate": "2026-09-01",
            "subject": "Dispensasi Regresi",
            "subjectKind": "STUDENT",
            "subjects": subjects,
            "details": {
                "type": "DISPENSATION",
                "activityName": "POSPEDA",
                "startDate": "2026-09-02",
                "endDate": "2026-09-03",
                "reason": "Mengikuti lomba"
            },
            "bodyText": "Mohon izin dispensasi."
        })),
    )
    .await
}

async fn verify_dispensation_cross_student_patch(
    app: &Router,
    ids: &TestIds,
    ev_a_id: &str,
) -> TestResult {
    let (disp_201, disp) =
        create_dispensation_draft(app, json!([{ "studentId": ids.student_a }])).await?;
    assert_eq!(disp_201, StatusCode::CREATED);
    let disp_id = disp["data"]["id"].as_str().ok_or("missing disp id")?;
    let (link_201, _) = send_json(
        app,
        Method::POST,
        &format!("/counseling-letters/{disp_id}/attachments/link-evidence"),
        "tok-staff",
        Some(json!({ "incidentEvidenceId": ev_a_id })),
    )
    .await?;
    assert_eq!(link_201, StatusCode::CREATED);

    let (swap_400, swap_body) = send_json(
        app,
        Method::PATCH,
        &format!("/counseling-letters/{disp_id}"),
        "tok-staff",
        Some(json!({ "subjects": [{ "studentId": ids.student_b }] })),
    )
    .await?;
    assert_eq!(swap_400, StatusCode::BAD_REQUEST);
    assert_eq!(swap_body["code"], "CROSS_STUDENT_EVIDENCE");

    let (ext_400, ext_body) = send_json(
        app,
        Method::PATCH,
        &format!("/counseling-letters/{disp_id}"),
        "tok-staff",
        Some(json!({
            "subjectKind": "EXTERNAL_PERSON",
            "subjects": [{ "name": "Ustadz Pembina", "classOrRole": "Pembina" }]
        })),
    )
    .await?;
    assert_eq!(ext_400, StatusCode::BAD_REQUEST);
    assert_eq!(ext_body["code"], "CROSS_STUDENT_EVIDENCE");

    let (keep_200, _) = send_json(
        app,
        Method::PATCH,
        &format!("/counseling-letters/{disp_id}"),
        "tok-staff",
        Some(
            json!({ "subjects": [{ "studentId": ids.student_a }, { "studentId": ids.student_b }] }),
        ),
    )
    .await?;
    assert_eq!(keep_200, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_rejects_cross_student_linked_evidence_on_student_change(pool: PgPool) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage)?;

    let (_, ev_a_id, _) =
        seed_incident_with_evidence(&app, ids.student_a, "a-patch.png", 11).await?;
    let warn = create_warning_draft(&app, ids.student_a, 1, "2026-09-10").await?;
    let warn_id = warn["data"]["id"].as_str().ok_or("missing warn id")?;
    let (link_201, _) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-letters/{warn_id}/attachments/link-evidence"),
        "tok-staff",
        Some(json!({ "incidentEvidenceId": ev_a_id })),
    )
    .await?;
    assert_eq!(link_201, StatusCode::CREATED);

    let (cross_400, cross_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-letters/{warn_id}"),
        "tok-staff",
        Some(json!({ "studentId": ids.student_b })),
    )
    .await?;
    assert_eq!(cross_400, StatusCode::BAD_REQUEST);
    assert_eq!(cross_body["code"], "CROSS_STUDENT_EVIDENCE");

    verify_dispensation_cross_student_patch(&app, &ids, &ev_a_id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn dispensation_single_student_long_class_or_role_truncates_classroom_mirror(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage)?;

    let role_a = "K".repeat(95);
    let role_b = "M".repeat(95);
    let (create_201, created) = create_dispensation_draft(
        &app,
        json!([{ "studentId": ids.student_a, "classOrRole": role_a }]),
    )
    .await?;
    assert_eq!(create_201, StatusCode::CREATED);
    assert_eq!(created["data"]["subjects"][0]["classOrRole"], role_a);
    assert_eq!(created["data"]["classroomName"], role_a[..80]);

    let disp_id = created["data"]["id"].as_str().ok_or("missing disp id")?;
    let (patch_200, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-letters/{disp_id}"),
        "tok-staff",
        Some(json!({ "subjects": [{ "studentId": ids.student_a, "classOrRole": role_b }] })),
    )
    .await?;
    assert_eq!(patch_200, StatusCode::OK);
    assert_eq!(patched["data"]["subjects"][0]["classOrRole"], role_b);
    assert_eq!(patched["data"]["classroomName"], role_b[..80]);
    Ok(())
}

async fn upload_incident_evidence_with_order(
    app: &Router,
    inc_id: &str,
    file_name: &str,
    tag: u8,
    fields: &[(&str, &str)],
) -> Result<String, Box<dyn std::error::Error>> {
    let (ev_201, ev) = send_multipart(
        app,
        &format!("/counseling-incidents/{inc_id}/evidences"),
        "tok-staff",
        file_name,
        "image/png",
        &png_sample(tag),
        fields,
    )
    .await?;
    assert_eq!(ev_201, StatusCode::CREATED);
    Ok(ev["data"]["id"].as_str().ok_or("missing ev id")?.to_owned())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_letter_with_incident_id_auto_links_evidences_without_duplicating_storage(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(SpyStorage::default());
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri(), storage.clone())?;

    let (inc_id, ev1_id, _) =
        seed_incident_with_evidence(&app, ids.student_a, "bukti-1.png", 51).await?;
    let ev2_id = upload_incident_evidence_with_order(
        &app,
        &inc_id,
        "bukti-2.png",
        52,
        &[("caption", "   "), ("sortOrder", "2")],
    )
    .await?;
    let s3_before = storage.len().await;

    let (created_201, created) = send_json(
        &app,
        Method::POST,
        "/counseling-letters",
        "tok-staff",
        Some(json!({
            "letterType": "WARNING_LETTER",
            "letterDate": "2026-09-20",
            "subject": "SP Terkait Insiden",
            "studentId": ids.student_a,
            "incidentId": inc_id,
            "details": {
                "type": "WARNING_LETTER",
                "warningLevel": 1,
                "ethicsArticle": "Pasal 2",
                "ethicsDescription": "Tata tertib asrama"
            }
        })),
    )
    .await?;
    assert_eq!(created_201, StatusCode::CREATED);
    assert_eq!(storage.len().await, s3_before);
    assert_eq!(created["data"]["attachmentLabel"], "2 berkas bukti");
    let atts = created["data"]["attachments"]
        .as_array()
        .ok_or("missing attachments")?;
    assert_eq!(atts.len(), 2);
    assert_eq!(atts[0]["sourceIncidentEvidenceId"], ev1_id);
    assert_eq!(atts[0]["label"], "Bukti A");
    assert_eq!(atts[0]["includeInPrint"], true);
    assert_eq!(atts[1]["sourceIncidentEvidenceId"], ev2_id);
    assert_eq!(atts[1]["label"], "bukti-2.png");
    assert_eq!(atts[1]["includeInPrint"], true);
    Ok(())
}
