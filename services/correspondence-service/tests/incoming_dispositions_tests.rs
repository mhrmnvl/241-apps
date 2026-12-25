use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::header::{
    AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Method, Request, StatusCode};
use correspondence_service::modules::{dashboard, incoming, lookups, me_dispositions, outgoing};
use correspondence_service::platform::LookupOutcome;
use correspondence_service::platform::academic_lookup::{
    AcademicLookupPort, ActiveAcademicYearRef, ClassroomRef,
};
use correspondence_service::platform::employee_lookup::{EmployeeDirectoryRow, EmployeeLookupPort};
use correspondence_service::platform::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use correspondence_service::platform::student_lookup::{StudentDirectoryRow, StudentLookupPort};
use correspondence_service::state::CorrespondenceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SAMPLE_PDF_V1: &[u8] = b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n";
const SAMPLE_PNG_V1: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
const BOUNDARY: &str = "----correspondence-incoming-boundary";

#[derive(Default)]
struct FakeStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    deleted_keys: Mutex<Vec<String>>,
}

impl FakeStorage {
    async fn contains(&self, key: &str) -> bool {
        self.objects.lock().await.contains_key(key)
    }

    async fn deleted_keys(&self) -> Vec<String> {
        self.deleted_keys.lock().await.clone()
    }
}

#[async_trait]
impl ObjectStoragePort for FakeStorage {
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
        self.deleted_keys.lock().await.push(key.to_owned());
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

struct FakeIdentityPort {
    staff: Uuid,
    alice: Uuid,
    bob: Uuid,
}

#[async_trait]
impl IdentityPort for FakeIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let (user_id, perms): (Uuid, Vec<&str>) = match access_token {
            "staff" => (
                self.staff,
                vec![
                    "correspondence-incoming.read",
                    "correspondence-incoming.create",
                    "correspondence-incoming.update",
                    "correspondence-incoming.delete",
                    "correspondence-dispositions.manage",
                    "correspondence-dispositions.read",
                    "correspondence-letters.read",
                    "correspondence-letters.create",
                    "correspondence-letters.update",
                    "correspondence-letters.void",
                ],
            ),
            "alice" => (
                self.alice,
                vec![
                    "correspondence-dispositions.read-own",
                    "correspondence-dispositions.update-own",
                ],
            ),
            "bob" => (
                self.bob,
                vec![
                    "correspondence-dispositions.read-own",
                    "correspondence-dispositions.update-own",
                ],
            ),
            "own-only" => (self.alice, vec!["correspondence-dispositions.read-own"]),
            _ => return Ok(None),
        };
        Ok(Some(Identity {
            user_id: user_id.to_string(),
            username: format!("{access_token}@mts241.sch.id"),
            session_id: "sess-incoming".to_owned(),
            roles: Vec::new(),
            permissions: perms.into_iter().map(str::to_owned).collect(),
        }))
    }
}

#[derive(Default)]
struct FakeAuditLog {
    entries: Mutex<Vec<AuditLogEntry>>,
}

impl FakeAuditLog {
    async fn actions(&self) -> Vec<(String, String)> {
        self.entries
            .lock()
            .await
            .iter()
            .map(|entry| (entry.action.clone(), entry.resource.clone()))
            .collect()
    }
}

#[async_trait]
impl AuditLogClient for FakeAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.entries.lock().await.push(entry);
        Ok(())
    }
}

#[derive(Default)]
struct MockIdentityLookup {
    school_profile: Option<SchoolProfileRef>,
    school_degraded: bool,
    profiles: HashMap<Uuid, PersonProfileRef>,
    profiles_degraded: bool,
}

#[async_trait]
impl IdentityLookupPort for MockIdentityLookup {
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>> {
        if self.school_degraded {
            LookupOutcome::degraded(None)
        } else {
            LookupOutcome::ok(self.school_profile.clone())
        }
    }

    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>> {
        if self.profiles_degraded {
            return LookupOutcome::degraded(HashMap::new());
        }
        let found = user_ids
            .iter()
            .filter_map(|id| self.profiles.get(id).map(|p| (*id, p.clone())))
            .collect();
        LookupOutcome::ok(found)
    }
}

#[derive(Default)]
struct MockAcademicLookup {
    active_year: Option<ActiveAcademicYearRef>,
    year_degraded: bool,
    classrooms: Vec<ClassroomRef>,
    classrooms_degraded: bool,
}

#[async_trait]
impl AcademicLookupPort for MockAcademicLookup {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<ActiveAcademicYearRef>> {
        if self.year_degraded {
            LookupOutcome::degraded(None)
        } else {
            LookupOutcome::ok(self.active_year.clone())
        }
    }

    async fn list_classrooms(&self, _academic_year_id: Uuid) -> LookupOutcome<Vec<ClassroomRef>> {
        if self.classrooms_degraded {
            LookupOutcome::degraded(Vec::new())
        } else {
            LookupOutcome::ok(self.classrooms.clone())
        }
    }
}

#[derive(Default)]
struct MockEmployeeLookup {
    employees: Vec<EmployeeDirectoryRow>,
    degraded: bool,
}

#[async_trait]
impl EmployeeLookupPort for MockEmployeeLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        if self.degraded {
            LookupOutcome::degraded(Vec::new())
        } else {
            LookupOutcome::ok(self.employees.clone())
        }
    }
}

#[derive(Default)]
struct MockStudentLookup {
    students: Vec<StudentDirectoryRow>,
    degraded: bool,
}

#[async_trait]
impl StudentLookupPort for MockStudentLookup {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentDirectoryRow>> {
        if self.degraded {
            LookupOutcome::degraded(Vec::new())
        } else {
            LookupOutcome::ok(self.students.clone())
        }
    }
}

struct TestHarness {
    staff_id: Uuid,
    alice_id: Uuid,
    bob_id: Uuid,
    app: Router,
    storage: Arc<FakeStorage>,
    audit_log: Arc<FakeAuditLog>,
}

impl TestHarness {
    fn new(pool: PgPool) -> Self {
        Self::with_lookups(
            pool,
            MockIdentityLookup::default(),
            MockAcademicLookup::default(),
            MockEmployeeLookup::default(),
            MockStudentLookup::default(),
        )
    }

    fn with_lookups(
        pool: PgPool,
        identity_lookup: MockIdentityLookup,
        academic_lookup: MockAcademicLookup,
        employee_lookup: MockEmployeeLookup,
        student_lookup: MockStudentLookup,
    ) -> Self {
        let staff_id = Uuid::new_v4();
        let alice_id = Uuid::new_v4();
        let bob_id = Uuid::new_v4();
        let storage = Arc::new(FakeStorage::default());
        let audit_log = Arc::new(FakeAuditLog::default());
        let state = CorrespondenceState {
            pool,
            tz: jakarta_tz(),
            provisioning_token: "test-prov".to_owned(),
            identity: Arc::new(FakeIdentityPort {
                staff: staff_id,
                alice: alice_id,
                bob: bob_id,
            }),
            audit_log: audit_log.clone(),
            storage: storage.clone(),
            identity_lookup: Arc::new(identity_lookup),
            academic_lookup: Arc::new(academic_lookup),
            employee_lookup: Arc::new(employee_lookup),
            student_lookup: Arc::new(student_lookup),
        };
        let upload_routes = incoming::upload_router()
            .merge(outgoing::upload_router())
            .layer(DefaultBodyLimit::max(6 * 1024 * 1024));
        let app = incoming::router()
            .merge(me_dispositions::router())
            .merge(lookups::router())
            .merge(dashboard::router())
            .merge(outgoing::router())
            .merge(upload_routes)
            .with_state(state);
        Self {
            staff_id,
            alice_id,
            bob_id,
            app,
            storage,
            audit_log,
        }
    }
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let payload = if let Some(val) = body {
        req = req.header(CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, json))
}

fn multipart_body(filename: &str, content_type: &str, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
    out.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\n\
             Content-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    out.extend_from_slice(bytes);
    out.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    out
}

async fn send_upload(
    app: &Router,
    uri: &str,
    token: &str,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .header(
            CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(multipart_body(filename, content_type, bytes)))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let body = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body).unwrap_or(Value::Null)
    };
    Ok((status, json))
}

async fn send_download(
    app: &Router,
    uri: &str,
    token: &str,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?.to_vec();
    Ok((status, headers, bytes))
}

async fn create_incoming_letter(
    app: &Router,
    origin: &str,
    letter_date: &str,
    received_date: &str,
    sender: &str,
    subject: &str,
    urgency: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, resp) = send_json(
        app,
        Method::POST,
        "/correspondence/incoming-letters",
        "staff",
        Some(json!({
            "originLetterNumber": origin,
            "letterDate": letter_date,
            "receivedDate": received_date,
            "senderName": sender,
            "subject": subject,
            "urgency": urgency
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(resp["data"].clone())
}

async fn create_disposition_manual(
    app: &Router,
    incoming_id: &str,
    assignee_user_id: Uuid,
    assignee_name: &str,
    instruction: &str,
    due_date: Option<&str>,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, resp) = send_json(
        app,
        Method::POST,
        &format!("/correspondence/incoming-letters/{incoming_id}/dispositions"),
        "staff",
        Some(json!({
            "assigneeUserId": assignee_user_id,
            "assigneeName": assignee_name,
            "assigneePosition": "Wakamad",
            "instruction": instruction,
            "dueDate": due_date
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(resp["data"].clone())
}

async fn assert_attachment_download(
    app: &Router,
    uri: &str,
    expected_bytes: &[u8],
    expected_filename: &str,
) -> TestResult {
    let (dl_status, headers, bytes) = send_download(app, uri, "staff").await?;
    assert_eq!(dl_status, StatusCode::OK);
    assert_eq!(bytes, expected_bytes);
    assert_eq!(
        headers
            .get(X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        headers.get(CACHE_CONTROL).and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    let disp = headers
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .ok_or("missing content-disposition")?;
    assert!(disp.starts_with(&format!("attachment; filename=\"{expected_filename}\"")));
    Ok(())
}

async fn verify_incoming_file_roundtrip(harness: &TestHarness, id: &str) -> TestResult {
    let upload_uri = format!("/correspondence/incoming-letters/{id}/file");
    let (st1, up1) = send_upload(
        &harness.app,
        &upload_uri,
        "staff",
        "scan-v1.pdf",
        "application/pdf",
        SAMPLE_PDF_V1,
    )
    .await?;
    assert_eq!(st1, StatusCode::OK);
    let key1 = up1["data"]["fileStorageKey"]
        .as_str()
        .ok_or("missing fileStorageKey")?
        .to_owned();
    assert!(key1.starts_with("correspondence/incoming/"));
    assert!(harness.storage.contains(&key1).await);

    assert_attachment_download(&harness.app, &upload_uri, SAMPLE_PDF_V1, "scan-v1.pdf").await?;

    let (st2, up2) = send_upload(
        &harness.app,
        &upload_uri,
        "staff",
        "scan-v2.png",
        "image/png",
        SAMPLE_PNG_V1,
    )
    .await?;
    assert_eq!(st2, StatusCode::OK);
    let key2 = up2["data"]["fileStorageKey"]
        .as_str()
        .ok_or("missing second fileStorageKey")?;
    assert_ne!(key1, key2);
    assert!(harness.storage.deleted_keys().await.contains(&key1));
    assert!(harness.storage.contains(key2).await);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn incoming_agenda_numbers_allocate_atomically_per_year_and_reject_year_change(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool);
    let mut handles = Vec::new();
    for idx in 0..8_usize {
        let app = harness.app.clone();
        handles.push(tokio::spawn(async move {
            send_json(
                &app,
                Method::POST,
                "/correspondence/incoming-letters",
                "staff",
                Some(json!({
                    "originLetterNumber": format!("00{idx}/EXT/2026"),
                    "letterDate": "2026-04-01",
                    "receivedDate": "2026-04-02",
                    "senderName": "Kemenag Kab. Bandung",
                    "subject": format!("Undangan Koordinasi {idx}")
                })),
            )
            .await
            .map_err(|err| err.to_string())
        }));
    }
    let mut numbers = BTreeSet::new();
    let mut first_id = String::new();
    for handle in handles {
        let (status, resp) = handle.await??;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(resp["data"]["agendaYear"], 2026);
        assert!(
            resp["data"]
                .as_object()
                .is_some_and(|obj| { obj.contains_key("summary") && obj["summary"].is_null() })
        );
        let num = resp["data"]["agendaNumber"]
            .as_i64()
            .ok_or("missing agendaNumber")?;
        numbers.insert(num);
        if first_id.is_empty() {
            first_id = resp["data"]["id"].as_str().ok_or("missing id")?.to_owned();
        }
    }
    assert_eq!(numbers, (1..=8).collect::<BTreeSet<i64>>());

    let y2027 = create_incoming_letter(
        &harness.app,
        "001/EXT/2027",
        "2027-01-02",
        "2027-01-03",
        "Dinas Pendidikan",
        "Surat Tahun Baru",
        "IMPORTANT",
    )
    .await?;
    assert_eq!(y2027["agendaYear"], 2027);
    assert_eq!(y2027["agendaNumber"], 1);

    let (ok_status, updated) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/incoming-letters/{first_id}"),
        "staff",
        Some(json!({
            "receivedDate": "2026-05-10",
            "summary": "Ringkasan baru"
        })),
    )
    .await?;
    assert_eq!(ok_status, StatusCode::OK);
    assert_eq!(updated["data"]["receivedDate"], "2026-05-10");
    assert_eq!(updated["data"]["summary"], "Ringkasan baru");

    let (conflict_status, conflict_body) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/incoming-letters/{first_id}"),
        "staff",
        Some(json!({ "receivedDate": "2027-05-10" })),
    )
    .await?;
    assert_eq!(conflict_status, StatusCode::CONFLICT);
    assert_eq!(conflict_body["code"], "INCOMING_YEAR_LOCKED");

    verify_incoming_file_roundtrip(&harness, &first_id).await?;
    Ok(())
}

async fn create_disposition_with_status(
    app: &Router,
    incoming_id: &str,
    assignee: Uuid,
    name: &str,
    instruction: &str,
    target_status: Option<&str>,
) -> TestResult {
    let created =
        create_disposition_manual(app, incoming_id, assignee, name, instruction, None).await?;
    if let Some(status) = target_status {
        let disp_id = created["id"].as_str().ok_or("missing disp id")?;
        let (st, _) = send_json(
            app,
            Method::PATCH,
            &format!("/correspondence/dispositions/{disp_id}"),
            "staff",
            Some(json!({ "status": status })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
    }
    Ok(())
}

async fn seed_filter_letters(
    harness: &TestHarness,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut ids = Vec::new();
    let specs = [
        ("ORIG-A", "Pengirim Alpha", "Subjek Pertama", "NORMAL"),
        ("ORIG-B", "Pengirim Beta", "Subjek Kedua", "IMPORTANT"),
        ("ORIG-C", "Pengirim Gamma", "Subjek Ketiga", "URGENT"),
        ("ORIG-D", "Pengirim Delta", "Subjek Keempat", "NORMAL"),
    ];
    for (origin, sender, subject, urgency) in specs {
        let item = create_incoming_letter(
            &harness.app,
            origin,
            "2026-06-01",
            "2026-06-05",
            sender,
            subject,
            urgency,
        )
        .await?;
        ids.push(item["id"].as_str().ok_or("missing id")?.to_owned());
    }
    for (letter, assignee, name, instruction, status) in [
        (1, harness.alice_id, "Alice", "Pending", None),
        (
            2,
            harness.alice_id,
            "Alice",
            "In progress",
            Some("IN_PROGRESS"),
        ),
        (2, harness.bob_id, "Bob", "Pending", None),
        (3, harness.bob_id, "Bob", "Done", Some("COMPLETED")),
    ] {
        create_disposition_with_status(
            &harness.app,
            &ids[letter],
            assignee,
            name,
            instruction,
            status,
        )
        .await?;
    }
    Ok(ids)
}

#[sqlx::test(migrations = "./migrations")]
async fn incoming_search_matches_numeric_agenda_and_disposition_status_filters(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool);
    let ids = seed_filter_letters(&harness).await?;

    let (st_num, num_resp) = send_json(
        &harness.app,
        Method::GET,
        "/correspondence/incoming-letters?search=2",
        "staff",
        None,
    )
    .await?;
    assert_eq!(st_num, StatusCode::OK);
    assert_eq!(num_resp["meta"]["total"], 1);
    assert_eq!(num_resp["data"][0]["id"], ids[1]);
    assert_eq!(num_resp["data"][0]["agendaNumber"], 2);
    assert_eq!(
        num_resp["data"][0]["dispositions"].as_array().map(Vec::len),
        Some(1)
    );

    for (filter, expected_idx) in [
        ("NONE", 0_usize),
        ("PENDING", 1),
        ("IN_PROGRESS", 2),
        ("COMPLETED", 3),
    ] {
        let (st, resp) = send_json(
            &harness.app,
            Method::GET,
            &format!("/correspondence/incoming-letters?dispositionStatus={filter}"),
            "staff",
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(resp["meta"]["total"], 1);
        assert_eq!(resp["data"][0]["id"], ids[expected_idx]);
        assert_eq!(resp["data"][0]["dispositionStatus"], filter);
    }

    let (st_tie, tie_resp) = send_json(
        &harness.app,
        Method::GET,
        "/correspondence/incoming-letters?sortBy=receivedDate&sortOrder=desc",
        "staff",
        None,
    )
    .await?;
    assert_eq!(st_tie, StatusCode::OK);
    let returned_ids: Vec<String> = tie_resp["data"]
        .as_array()
        .ok_or("data not array")?
        .iter()
        .filter_map(|row| row["id"].as_str().map(str::to_owned))
        .collect();
    let mut expected_sorted = ids;
    expected_sorted.sort();
    assert_eq!(returned_ids, expected_sorted);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn soft_deleting_incoming_cascades_to_active_dispositions(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let letter = create_incoming_letter(
        &harness.app,
        "DEL/01/2026",
        "2026-07-01",
        "2026-07-02",
        "Pengirim Hapus",
        "Surat Untuk Dihapus",
        "NORMAL",
    )
    .await?;
    let letter_id = letter["id"].as_str().ok_or("missing letter id")?;
    let d1 = create_disposition_manual(
        &harness.app,
        letter_id,
        harness.alice_id,
        "Alice",
        "Disposisi 1",
        None,
    )
    .await?;
    let d2 = create_disposition_manual(
        &harness.app,
        letter_id,
        harness.bob_id,
        "Bob",
        "Disposisi 2",
        None,
    )
    .await?;
    let d1_id = d1["id"].as_str().ok_or("missing d1 id")?;
    let d2_id = d2["id"].as_str().ok_or("missing d2 id")?;

    let (del_status, _) = send_json(
        &harness.app,
        Method::DELETE,
        &format!("/correspondence/incoming-letters/{letter_id}"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);

    let (get_status, _) = send_json(
        &harness.app,
        Method::GET,
        &format!("/correspondence/incoming-letters/{letter_id}"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(get_status, StatusCode::NOT_FOUND);

    let active_disp_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM letter_dispositions WHERE incoming_letter_id = $1::uuid AND deleted_at IS NULL",
    )
    .bind(letter_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(active_disp_count, 0);

    let updated_by_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM letter_dispositions WHERE incoming_letter_id = $1::uuid AND updated_by_id = $2",
    )
    .bind(letter_id)
    .bind(harness.staff_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(updated_by_count, 2);

    for disp_id in [d1_id, d2_id] {
        let (st, _) = send_json(
            &harness.app,
            Method::PATCH,
            &format!("/correspondence/dispositions/{disp_id}"),
            "staff",
            Some(json!({ "status": "COMPLETED" })),
        )
        .await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    let actions = harness.audit_log.actions().await;
    assert!(actions.contains(&(
        "correspondence-incoming.delete".to_owned(),
        "incoming_letter".to_owned()
    )));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn disposition_assignee_resolution_degrades_to_manual_fallback_and_rejects_blank(
    pool: PgPool,
) -> TestResult {
    let target_user = Uuid::new_v4();
    let long_name = "A".repeat(180);
    let long_pos = "Wakil Kepala ".repeat(20);
    let mut profiles = HashMap::new();
    profiles.insert(
        target_user,
        PersonProfileRef {
            user_id: target_user,
            name: long_name,
            gender: Some("L".to_owned()),
            birth_place: None,
            birth_date: None,
        },
    );
    let healthy = TestHarness::with_lookups(
        pool.clone(),
        MockIdentityLookup {
            profiles,
            ..Default::default()
        },
        MockAcademicLookup::default(),
        MockEmployeeLookup {
            employees: vec![EmployeeDirectoryRow {
                id: Uuid::new_v4(),
                user_id: target_user,
                nip: Some("19800101".to_owned()),
                positions: vec![long_pos],
            }],
            degraded: false,
        },
        MockStudentLookup::default(),
    );
    let letter = create_incoming_letter(
        &healthy.app,
        "RES/01/2026",
        "2026-08-01",
        "2026-08-01",
        "Pengirim",
        "Resolusi Assignee",
        "NORMAL",
    )
    .await?;
    let letter_id = letter["id"].as_str().ok_or("missing letter id")?;

    let (st_ok, resolved) = send_json(
        &healthy.app,
        Method::POST,
        &format!("/correspondence/incoming-letters/{letter_id}/dispositions"),
        "staff",
        Some(json!({
            "assigneeUserId": target_user,
            "instruction": "Tindak lanjuti segera"
        })),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(
        resolved["data"]["assigneeNameSnapshot"]
            .as_str()
            .map(|s| s.chars().count()),
        Some(150)
    );
    assert_eq!(
        resolved["data"]["assigneePositionSnapshot"]
            .as_str()
            .map(|s| s.chars().count()),
        Some(150)
    );

    let degraded = TestHarness::with_lookups(
        pool,
        MockIdentityLookup {
            profiles_degraded: true,
            ..Default::default()
        },
        MockAcademicLookup::default(),
        MockEmployeeLookup {
            employees: Vec::new(),
            degraded: true,
        },
        MockStudentLookup::default(),
    );
    let (st_blank, err_blank) = send_json(
        &degraded.app,
        Method::POST,
        &format!("/correspondence/incoming-letters/{letter_id}/dispositions"),
        "staff",
        Some(json!({
            "assigneeUserId": target_user,
            "assigneeName": "   ",
            "instruction": "Tanpa nama"
        })),
    )
    .await?;
    assert_eq!(st_blank, StatusCode::BAD_REQUEST);
    assert_eq!(err_blank["code"], "ASSIGNEE_NAME_REQUIRED");

    let (st_fallback, fallback) = send_json(
        &degraded.app,
        Method::POST,
        &format!("/correspondence/incoming-letters/{letter_id}/dispositions"),
        "staff",
        Some(json!({
            "assigneeUserId": target_user,
            "assigneeName": "Nama Manual Fallback",
            "assigneePosition": "Staf Tata Usaha",
            "instruction": "Kerjakan secara manual"
        })),
    )
    .await?;
    assert_eq!(st_fallback, StatusCode::CREATED);
    assert_eq!(
        fallback["data"]["assigneeNameSnapshot"],
        "Nama Manual Fallback"
    );
    assert_eq!(
        fallback["data"]["assigneePositionSnapshot"],
        "Staf Tata Usaha"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn disposition_status_transitions_manage_completed_at_and_preserve_on_repeated_done(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool);
    let letter = create_incoming_letter(
        &harness.app,
        "TRN/01/2026",
        "2026-09-01",
        "2026-09-01",
        "Pengirim Transisi",
        "Uji Transisi Disposisi",
        "URGENT",
    )
    .await?;
    let letter_id = letter["id"].as_str().ok_or("missing letter id")?;
    let created = create_disposition_manual(
        &harness.app,
        letter_id,
        harness.alice_id,
        "Alice",
        "Instruksi awal",
        Some("2026-09-10"),
    )
    .await?;
    let disp_id = created["id"].as_str().ok_or("missing disp id")?;
    assert_eq!(created["status"], "PENDING");
    assert!(created["completedAt"].is_null());
    assert_eq!(created["dueDate"], "2026-09-10");

    let (st1, r1) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/dispositions/{disp_id}"),
        "staff",
        Some(json!({ "status": "IN_PROGRESS", "dueDate": null })),
    )
    .await?;
    assert_eq!(st1, StatusCode::OK);
    assert_eq!(r1["data"]["status"], "IN_PROGRESS");
    assert!(r1["data"]["completedAt"].is_null());
    assert!(r1["data"]["dueDate"].is_null());

    let (st2, r2) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/dispositions/{disp_id}"),
        "staff",
        Some(json!({ "status": "COMPLETED", "completionNote": "Sudah beres" })),
    )
    .await?;
    assert_eq!(st2, StatusCode::OK);
    let completed_at_1 = r2["data"]["completedAt"]
        .as_str()
        .ok_or("completedAt should be set")?
        .to_owned();

    tokio::time::sleep(std::time::Duration::from_millis(15)).await;
    let (st3, r3) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/dispositions/{disp_id}"),
        "staff",
        Some(json!({ "status": "COMPLETED", "completionNote": "Catatan revisi" })),
    )
    .await?;
    assert_eq!(st3, StatusCode::OK);
    assert_eq!(
        r3["data"]["completedAt"].as_str(),
        Some(completed_at_1.as_str())
    );
    assert_eq!(r3["data"]["completionNote"], "Catatan revisi");

    let (st4, r4) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/dispositions/{disp_id}"),
        "staff",
        Some(json!({ "status": "PENDING" })),
    )
    .await?;
    assert_eq!(st4, StatusCode::OK);
    assert!(r4["data"]["completedAt"].is_null());

    let (st_del, _) = send_json(
        &harness.app,
        Method::DELETE,
        &format!("/correspondence/dispositions/{disp_id}"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_get, parent) = send_json(
        &harness.app,
        Method::GET,
        &format!("/correspondence/incoming-letters/{letter_id}"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(
        parent["data"]["dispositions"].as_array().map(Vec::len),
        Some(0)
    );
    Ok(())
}

async fn assert_alice_cannot_access_bob(app: &Router, bob_disp_id: &str) -> TestResult {
    let (st_get, _) = send_json(
        app,
        Method::GET,
        &format!("/correspondence/me/dispositions/{bob_disp_id}"),
        "alice",
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::NOT_FOUND);

    let (st_patch, _) = send_json(
        app,
        Method::PATCH,
        &format!("/correspondence/me/dispositions/{bob_disp_id}"),
        "alice",
        Some(json!({ "status": "COMPLETED" })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::NOT_FOUND);

    let (st_file, _, _) = send_download(
        app,
        &format!("/correspondence/me/dispositions/{bob_disp_id}/incoming-file"),
        "alice",
    )
    .await?;
    assert_eq!(st_file, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_dispositions_strict_ownership_returns_404_for_other_users_and_deleted_parent(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let letter = create_incoming_letter(
        &harness.app,
        "ME/01/2026",
        "2026-10-01",
        "2026-10-02",
        "Pengirim Mandiri",
        "Surat Disposisi Mandiri",
        "IMPORTANT",
    )
    .await?;
    let letter_id = letter["id"].as_str().ok_or("missing letter id")?;
    let (up_st, _) = send_upload(
        &harness.app,
        &format!("/correspondence/incoming-letters/{letter_id}/file"),
        "staff",
        "undangan.pdf",
        "application/pdf",
        SAMPLE_PDF_V1,
    )
    .await?;
    assert_eq!(up_st, StatusCode::OK);

    let alice_disp = create_disposition_manual(
        &harness.app,
        letter_id,
        harness.alice_id,
        "Alice",
        "Hadiri rapat",
        None,
    )
    .await?;
    let bob_disp = create_disposition_manual(
        &harness.app,
        letter_id,
        harness.bob_id,
        "Bob",
        "Buat notulen",
        None,
    )
    .await?;
    let alice_disp_id = alice_disp["id"].as_str().ok_or("missing alice disp id")?;
    let bob_disp_id = bob_disp["id"].as_str().ok_or("missing bob disp id")?;

    let (st_list, list_resp) = send_json(
        &harness.app,
        Method::GET,
        "/correspondence/me/dispositions?search=1",
        "alice",
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(list_resp["meta"]["total"], 1);
    assert_eq!(list_resp["data"][0]["id"], alice_disp_id);
    assert_eq!(list_resp["data"][0]["incomingLetter"]["id"], letter_id);

    assert_alice_cannot_access_bob(&harness.app, bob_disp_id).await?;

    let (dl_st, headers, bytes) = send_download(
        &harness.app,
        &format!("/correspondence/me/dispositions/{alice_disp_id}/incoming-file"),
        "alice",
    )
    .await?;
    assert_eq!(dl_st, StatusCode::OK);
    assert_eq!(bytes, SAMPLE_PDF_V1);
    assert_eq!(
        headers
            .get(X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );

    let (st_patch, patched) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/me/dispositions/{alice_disp_id}"),
        "alice",
        Some(json!({ "status": "COMPLETED", "completionNote": "Sudah dihadiri" })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);
    assert_eq!(patched["data"]["status"], "COMPLETED");
    assert!(patched["data"]["completedAt"].is_string());

    sqlx::query("UPDATE incoming_letters SET deleted_at = now() WHERE id = $1::uuid")
        .bind(letter_id)
        .execute(&pool)
        .await?;

    let (st_after_list, after_list) = send_json(
        &harness.app,
        Method::GET,
        "/correspondence/me/dispositions",
        "alice",
        None,
    )
    .await?;
    assert_eq!(st_after_list, StatusCode::OK);
    assert_eq!(after_list["meta"]["total"], 0);

    assert_alice_cannot_access_bob(&harness.app, alice_disp_id).await?;
    Ok(())
}

fn make_profile(user_id: Uuid, name: &str, gender: &str) -> (Uuid, PersonProfileRef) {
    (
        user_id,
        PersonProfileRef {
            user_id,
            name: name.to_owned(),
            gender: Some(gender.to_owned()),
            birth_place: None,
            birth_date: None,
        },
    )
}

fn build_healthy_directories(
    s1_user: Uuid,
    s2_user: Uuid,
    e1_user: Uuid,
    class_id: Uuid,
) -> (MockEmployeeLookup, MockStudentLookup) {
    let employee = MockEmployeeLookup {
        employees: vec![EmployeeDirectoryRow {
            id: Uuid::new_v4(),
            user_id: e1_user,
            nip: Some("19850101".to_owned()),
            positions: vec!["Kepala Madrasah".to_owned()],
        }],
        degraded: false,
    };
    let students = MockStudentLookup {
        students: vec![
            StudentDirectoryRow {
                id: Uuid::new_v4(),
                user_id: s1_user,
                nis: "241001".to_owned(),
                nisn: "00112233".to_owned(),
                active_classroom_id: Some(class_id),
            },
            StudentDirectoryRow {
                id: Uuid::new_v4(),
                user_id: s2_user,
                nis: "241002".to_owned(),
                nisn: "00445566".to_owned(),
                active_classroom_id: None,
            },
        ],
        degraded: false,
    };
    (employee, students)
}

fn build_healthy_lookup_harness(pool: PgPool) -> TestHarness {
    let (year_id, class_id) = (Uuid::new_v4(), Uuid::new_v4());
    let (s1_user, s2_user, e1_user) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let profiles = HashMap::from([
        make_profile(s1_user, "Zaid Ahmad", "L"),
        make_profile(s2_user, "Aisyah Putri", "P"),
        make_profile(e1_user, "Ustadz Hasan", "L"),
    ]);
    let identity = MockIdentityLookup {
        school_profile: Some(SchoolProfileRef {
            name: "MTs Persis 241 Al-Ikhlash".to_owned(),
            email: None,
            phone: None,
            nsm: None,
            npsn: None,
            address: Some("Bandung".to_owned()),
        }),
        profiles,
        ..Default::default()
    };
    let academic = MockAcademicLookup {
        active_year: Some(ActiveAcademicYearRef {
            id: year_id,
            name: "2026/2027".to_owned(),
        }),
        classrooms: vec![ClassroomRef {
            id: class_id,
            code: "7A".to_owned(),
            name: Some("VII-A".to_owned()),
            grade_level: Some(7),
            grade_name: None,
        }],
        ..Default::default()
    };
    let (employee, students) = build_healthy_directories(s1_user, s2_user, e1_user, class_id);
    TestHarness::with_lookups(pool, identity, academic, employee, students)
}

async fn get_ok_json(
    app: &Router,
    uri: &str,
    token: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, body) = send_json(app, Method::GET, uri, token, None).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(body)
}

async fn assert_healthy_lookups(app: &Router) -> TestResult {
    let ctx = get_ok_json(app, "/correspondence/lookups/context", "own-only").await?;
    assert_eq!(ctx["data"]["activeAcademicYearName"], "2026/2027");
    assert_eq!(ctx["data"]["degraded"], false);

    let stu = get_ok_json(app, "/correspondence/lookups/students", "staff").await?;
    assert_eq!(stu["meta"]["degraded"], false);
    assert_eq!(stu["data"][0]["name"], "Aisyah Putri");
    assert_eq!(stu["data"][1]["name"], "Zaid Ahmad");
    assert_eq!(stu["data"][1]["classroomName"], "VII-A");

    let stu_f = get_ok_json(
        app,
        "/correspondence/lookups/students?search=vii-a",
        "staff",
    )
    .await?;
    assert_eq!(stu_f["data"].as_array().map(Vec::len), Some(1));

    let emp = get_ok_json(
        app,
        "/correspondence/lookups/employees?search=madrasah",
        "staff",
    )
    .await?;
    assert_eq!(emp["meta"]["degraded"], false);
    assert_eq!(emp["data"][0]["name"], "Ustadz Hasan");
    Ok(())
}

async fn assert_degraded_lookups(pool: PgPool) -> TestResult {
    let degraded = TestHarness::with_lookups(
        pool,
        MockIdentityLookup {
            school_degraded: true,
            profiles_degraded: true,
            ..Default::default()
        },
        MockAcademicLookup {
            year_degraded: true,
            classrooms_degraded: true,
            ..Default::default()
        },
        MockEmployeeLookup {
            employees: Vec::new(),
            degraded: true,
        },
        MockStudentLookup {
            students: Vec::new(),
            degraded: true,
        },
    );
    let ctx = get_ok_json(&degraded.app, "/correspondence/lookups/context", "staff").await?;
    assert_eq!(ctx["data"]["degraded"], true);
    let stu = get_ok_json(&degraded.app, "/correspondence/lookups/students", "staff").await?;
    assert_eq!(stu["meta"]["degraded"], true);
    let emp = get_ok_json(&degraded.app, "/correspondence/lookups/employees", "staff").await?;
    assert_eq!(emp["meta"]["degraded"], true);
    Ok(())
}

async fn verify_lookups_healthy_and_degraded(pool: PgPool) -> TestResult {
    let healthy = build_healthy_lookup_harness(pool.clone());
    assert_healthy_lookups(&healthy.app).await?;
    assert_degraded_lookups(pool).await
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_counts_match_year_scoped_outgoing_incoming_and_pending_dispositions(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let category_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM letter_categories WHERE code = 'SPem' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;

    let outgoing_rows = [
        (2026_i32, "DRAFT", false),
        (2026, "DRAFT", false),
        (2026, "RESERVED", false),
        (2026, "ISSUED", false),
        (2026, "ISSUED", false),
        (2026, "ISSUED", false),
        (2026, "VOIDED", false),
        (2026, "ISSUED", true),
        (2027, "ISSUED", false),
    ];
    for (idx, (year, status, deleted)) in outgoing_rows.into_iter().enumerate() {
        sqlx::query(
            "INSERT INTO outgoing_letters (
                category_id, mode, status, layout_type, letter_year, letter_date, city, subject,
                created_by_id, deleted_at
             ) VALUES (
                $1, 'COMPOSED', $2, 'FORMAL_LETTER', $3, make_date($3, 6, 1), 'Bandung', $4,
                $5, CASE WHEN $6 THEN now() ELSE NULL END
             )",
        )
        .bind(category_id)
        .bind(status)
        .bind(year)
        .bind(format!("Surat {idx}"))
        .bind(harness.staff_id)
        .bind(deleted)
        .execute(&pool)
        .await?;
    }

    let inc_2026_a = create_incoming_letter(
        &harness.app,
        "DASH/1/2026",
        "2026-05-01",
        "2026-05-01",
        "A",
        "Dash A",
        "NORMAL",
    )
    .await?;
    let inc_2026_b = create_incoming_letter(
        &harness.app,
        "DASH/2/2026",
        "2026-05-02",
        "2026-05-02",
        "B",
        "Dash B",
        "NORMAL",
    )
    .await?;
    let inc_2027 = create_incoming_letter(
        &harness.app,
        "DASH/1/2027",
        "2027-01-01",
        "2027-01-01",
        "C",
        "Dash C",
        "NORMAL",
    )
    .await?;
    let id_a = inc_2026_a["id"].as_str().ok_or("missing id_a")?;
    let id_b = inc_2026_b["id"].as_str().ok_or("missing id_b")?;
    let id_2027 = inc_2027["id"].as_str().ok_or("missing id_2027")?;

    let _p1 = create_disposition_manual(&harness.app, id_a, harness.alice_id, "Alice", "P1", None)
        .await?;
    let p2 =
        create_disposition_manual(&harness.app, id_a, harness.bob_id, "Bob", "P2", None).await?;
    let p3 = create_disposition_manual(&harness.app, id_b, harness.alice_id, "Alice", "P3", None)
        .await?;
    let _p2027 = create_disposition_manual(
        &harness.app,
        id_2027,
        harness.alice_id,
        "Alice",
        "P2027",
        None,
    )
    .await?;

    let p2_id = p2["id"].as_str().ok_or("missing p2")?;
    let p3_id = p3["id"].as_str().ok_or("missing p3")?;
    let (st_prog, _) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/dispositions/{p2_id}"),
        "staff",
        Some(json!({ "status": "IN_PROGRESS" })),
    )
    .await?;
    assert_eq!(st_prog, StatusCode::OK);
    let (st_done, _) = send_json(
        &harness.app,
        Method::PATCH,
        &format!("/correspondence/dispositions/{p3_id}"),
        "staff",
        Some(json!({ "status": "COMPLETED" })),
    )
    .await?;
    assert_eq!(st_done, StatusCode::OK);

    let (st_own, _) = send_json(
        &harness.app,
        Method::GET,
        "/correspondence/dashboard?year=2026",
        "own-only",
        None,
    )
    .await?;
    assert_eq!(st_own, StatusCode::OK);

    let (st_dash, dash) = send_json(
        &harness.app,
        Method::GET,
        "/correspondence/dashboard?year=2026",
        "staff",
        None,
    )
    .await?;
    assert_eq!(st_dash, StatusCode::OK);
    assert_eq!(dash["data"]["year"], 2026);
    assert_eq!(dash["data"]["outgoingIssuedCount"], 3);
    assert_eq!(dash["data"]["outgoingDraftCount"], 2);
    assert_eq!(dash["data"]["outgoingReservedCount"], 1);
    assert_eq!(dash["data"]["incomingCount"], 2);
    assert_eq!(dash["data"]["pendingDispositionCount"], 2);

    verify_lookups_healthy_and_degraded(pool).await?;
    Ok(())
}
