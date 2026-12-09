use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::header::{
    AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Method, Request, StatusCode};
use chrono::{NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Jakarta;
use correspondence_service::modules::outgoing::domain::resolve_letter_date;
use correspondence_service::modules::outgoing::number_policy::{
    format_letter_number, resolve_number_pattern,
};
use correspondence_service::modules::{outgoing, settings, signers};
use correspondence_service::platform::LookupOutcome;
use correspondence_service::platform::academic_lookup::{
    AcademicLookupPort, ActiveAcademicYearRef, ClassroomRef,
};
use correspondence_service::platform::hr_lookup::{EmployeeDirectoryRow, HrLookupPort};
use correspondence_service::platform::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use correspondence_service::platform::student_lookup::{StudentDirectoryRow, StudentLookupPort};
use correspondence_service::state::CorrespondenceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SAMPLE_PNG_V1: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
const SAMPLE_PNG_V2: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 9, 8, 7, 6];
const SAMPLE_PDF_V1: &[u8] = b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n";
const SAMPLE_PDF_V2: &[u8] = b"%PDF-1.7\n2 0 obj\n<<>>\nendobj\n%%EOF\n";
const BOUNDARY: &str = "----correspondence-outgoing-boundary";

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
            .ok_or_else(|| AppError::not_found("Objek penyimpanan tidak ditemukan"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.deleted_keys.lock().await.push(key.to_owned());
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

struct FakeIdentityPort {
    actor_id: Uuid,
}

#[async_trait]
impl IdentityPort for FakeIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let base_staff = vec![
            "correspondence-letters.read".to_owned(),
            "correspondence-letters.create".to_owned(),
            "correspondence-letters.update".to_owned(),
            "correspondence-letters.delete".to_owned(),
            "correspondence-letters.void".to_owned(),
            "correspondence-settings.read".to_owned(),
            "correspondence-settings.manage".to_owned(),
        ];
        let (roles, permissions) = match access_token {
            "staff" => (Vec::new(), base_staff),
            "signer" => {
                let mut perms = base_staff;
                perms.push("correspondence-letters.sign-digital".to_owned());
                (Vec::new(), perms)
            }
            "super-admin" => (vec!["SUPER_ADMIN".to_owned()], Vec::new()),
            "read-only" => (Vec::new(), vec!["correspondence-letters.read".to_owned()]),
            "no-perm" => (Vec::new(), Vec::new()),
            _ => return Ok(None),
        };
        Ok(Some(Identity {
            user_id: self.actor_id.to_string(),
            identifier: format!("{access_token}@mts241.sch.id"),
            session_id: "sess-outgoing".to_owned(),
            roles,
            permissions,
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

struct StubIdentityLookup;

#[async_trait]
impl IdentityLookupPort for StubIdentityLookup {
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>> {
        LookupOutcome::ok(None)
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>> {
        LookupOutcome::ok(HashMap::new())
    }
}

struct StubAcademicLookup;

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<ActiveAcademicYearRef>> {
        LookupOutcome::ok(None)
    }

    async fn list_classrooms(&self, _academic_year_id: Uuid) -> LookupOutcome<Vec<ClassroomRef>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct StubHrLookup;

#[async_trait]
impl HrLookupPort for StubHrLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct StubStudentLookup;

#[async_trait]
impl StudentLookupPort for StubStudentLookup {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentDirectoryRow>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct TestHarness {
    actor_id: Uuid,
    app: Router,
    storage: Arc<FakeStorage>,
    audit_log: Arc<FakeAuditLog>,
}

impl TestHarness {
    fn new(pool: PgPool) -> Self {
        let actor_id = Uuid::new_v4();
        let storage = Arc::new(FakeStorage::default());
        let audit_log = Arc::new(FakeAuditLog::default());
        let state = CorrespondenceState {
            pool,
            tz: Jakarta,
            provisioning_token: "test-prov".to_owned(),
            identity: Arc::new(FakeIdentityPort { actor_id }),
            audit_log: audit_log.clone(),
            storage: storage.clone(),
            identity_lookup: Arc::new(StubIdentityLookup),
            academic_lookup: Arc::new(StubAcademicLookup),
            hr_lookup: Arc::new(StubHrLookup),
            student_lookup: Arc::new(StubStudentLookup),
        };
        let upload_routes = settings::upload_router()
            .merge(signers::upload_router())
            .merge(outgoing::upload_router())
            .layer(DefaultBodyLimit::max(6 * 1024 * 1024));
        let app = settings::router()
            .merge(signers::router())
            .merge(outgoing::router())
            .merge(upload_routes)
            .with_state(state);
        Self {
            actor_id,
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

async fn assert_err_code(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
    expected_status: StatusCode,
    expected_code: &str,
) -> TestResult {
    let (status, resp) = send_json(app, method, uri, token, body).await?;
    assert_eq!(status, expected_status);
    assert_eq!(resp["code"], expected_code);
    Ok(())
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
    let raw = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = serde_json::from_slice(&raw)?;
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
    let body = to_bytes(resp.into_body(), usize::MAX).await?.to_vec();
    Ok((status, headers, body))
}

fn str_field<'a>(val: &'a Value, field: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    val.get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {field}").into())
}

fn array_field<'a>(val: &'a Value, field: &str) -> Result<&'a [Value], Box<dyn std::error::Error>> {
    val.get(field)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing array field {field}").into())
}

async fn seeded_category_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM letter_categories WHERE code = $1 AND deleted_at IS NULL")
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn create_active_signer(app: &Router) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (status, resp) = send_json(
        app,
        Method::POST,
        "/correspondence/signers",
        "staff",
        Some(json!({
            "name": "H. Ahmad Fauzi, S.Pd.I.",
            "title": "Kepala Madrasah",
            "nip": "198001012005011001",
            "isDefault": true,
            "isActive": true
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(Uuid::parse_str(str_field(&resp["data"], "id")?)?)
}

fn valid_decree_json() -> Value {
    json!({
        "headerTitle": "SURAT KEPUTUSAN KEPALA MADRASAH",
        "aboutTitle": "PEMBENTUKAN PANITIA KEGIATAN",
        "considering": ["Bahwa perlu dibentuk panitia."],
        "recalling": ["UU Sisdiknas."],
        "noticing": ["Rapat dewan guru."],
        "decisions": [
            { "ordinal": "KESATU", "content": "Membentuk panitia kegiatan madrasah." }
        ],
        "copies": ["Arsip TU"]
    })
}

#[test]
fn number_policy_formats_all_tokens_and_roman_months() -> TestResult {
    let expected_romans = [
        "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
    ];
    for (idx, roman) in expected_romans.iter().enumerate() {
        let month = u32::try_from(idx + 1)?;
        let date = NaiveDate::from_ymd_opt(2026, month, 15).ok_or("invalid date")?;
        let formatted = format_letter_number(
            "{seq}/{inst}/{code}/{romanMonth}/{month}/{year}",
            7,
            3,
            "PPI-MTs",
            "SPem",
            date,
        );
        assert_eq!(
            formatted,
            format!("007/PPI-MTs/SPem/{roman}/{month:02}/2026")
        );
    }

    let wide = format_letter_number(
        "{seq}-{code}-{year}",
        1234,
        3,
        "PPI-MTs",
        "SKep",
        NaiveDate::from_ymd_opt(2027, 1, 1).ok_or("invalid date")?,
    );
    assert_eq!(wide, "1234-SKep-2027");

    assert_eq!(
        resolve_number_pattern(Some(" {seq}/{code} "), "{seq}/{inst}/{code}/{year}"),
        "{seq}/{code}"
    );
    assert_eq!(
        resolve_number_pattern(Some("   "), "{seq}/{inst}/{code}/{year}"),
        "{seq}/{inst}/{code}/{year}"
    );
    assert_eq!(
        resolve_number_pattern(None, "{seq}/{inst}/{code}/{year}"),
        "{seq}/{inst}/{code}/{year}"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn parallel_issue_and_reserve_allocate_unique_contiguous_numbers(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let category_id = seeded_category_id(&pool, "SPem").await?;
    let signer_id = create_active_signer(&h.app).await?;

    let issue_req = |idx: usize| {
        let app = h.app.clone();
        async move {
            send_json(
                &app,
                Method::POST,
                "/correspondence/outgoing-letters",
                "staff",
                Some(json!({
                    "categoryId": category_id,
                    "letterDate": "2026-11-19",
                    "subject": format!("Surat Paralel {idx}"),
                    "signerId": signer_id,
                    "issueImmediately": true
                })),
            )
            .await
        }
    };
    let reserve_req = |idx: usize| {
        let app = h.app.clone();
        async move {
            send_json(
                &app,
                Method::POST,
                "/correspondence/outgoing-letters/reserve",
                "staff",
                Some(json!({
                    "categoryId": category_id,
                    "letterDate": "2026-11-19",
                    "subject": format!("Reservasi {idx}")
                })),
            )
            .await
        }
    };

    let (r1, r2, r3, r4, r5, r6, r7, r8) = tokio::join!(
        issue_req(1),
        reserve_req(2),
        issue_req(3),
        reserve_req(4),
        issue_req(5),
        reserve_req(6),
        issue_req(7),
        reserve_req(8),
    );
    let mut seqs = Vec::new();
    let mut numbers = std::collections::HashSet::new();
    for res in [r1, r2, r3, r4, r5, r6, r7, r8] {
        let (status, body) = res?;
        assert_eq!(status, StatusCode::CREATED);
        let seq = body["data"]["sequenceNumber"]
            .as_i64()
            .ok_or("missing sequenceNumber")?;
        let num = str_field(&body["data"], "letterNumber")?.to_owned();
        seqs.push(seq);
        assert!(numbers.insert(num));
    }
    seqs.sort_unstable();
    assert_eq!(seqs, vec![1, 2, 3, 4, 5, 6, 7, 8]);

    let single_pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(pool.connect_options().as_ref().clone())
        .await?;
    let single_h = TestHarness::new(single_pool.clone());

    sqlx::query("DELETE FROM correspondence_settings WHERE key = 'default'")
        .execute(&single_pool)
        .await?;

    let (s_imm, b_imm) = tokio::time::timeout(
        Duration::from_secs(5),
        send_json(
            &single_h.app,
            Method::POST,
            "/correspondence/outgoing-letters",
            "staff",
            Some(json!({
                "categoryId": category_id,
                "letterDate": "2026-11-19",
                "subject": "Single Conn Immediate",
                "signerId": signer_id,
                "issueImmediately": true
            })),
        ),
    )
    .await??;
    assert_eq!(s_imm, StatusCode::CREATED);
    assert_eq!(b_imm["data"]["sequenceNumber"], 9);

    let (s_draft, b_draft) = tokio::time::timeout(
        Duration::from_secs(5),
        send_json(
            &single_h.app,
            Method::POST,
            "/correspondence/outgoing-letters",
            "staff",
            Some(json!({
                "categoryId": category_id,
                "letterDate": "2026-11-19",
                "subject": "Single Conn Draft",
                "signerId": signer_id
            })),
        ),
    )
    .await??;
    assert_eq!(s_draft, StatusCode::CREATED);
    let draft_id = str_field(&b_draft["data"], "id")?.to_owned();

    let (s_issue, b_issue) = tokio::time::timeout(
        Duration::from_secs(5),
        send_json(
            &single_h.app,
            Method::POST,
            &format!("/correspondence/outgoing-letters/{draft_id}/issue"),
            "staff",
            None,
        ),
    )
    .await??;
    assert_eq!(s_issue, StatusCode::OK);
    assert_eq!(b_issue["data"]["sequenceNumber"], 10);
    assert_eq!(b_issue["data"]["status"], "ISSUED");
    Ok(())
}

async fn create_sanitized_draft(
    h: &TestHarness,
    spem_id: Uuid,
) -> Result<String, Box<dyn std::error::Error>> {
    let (bad_blank, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({ "categoryId": spem_id, "subject": "   " })),
    )
    .await?;
    assert_eq!(bad_blank, StatusCode::BAD_REQUEST);

    let (bad_mode_create, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "mode": "RESERVED_ONLY",
            "subject": "Invalid"
        })),
    )
    .await?;
    assert_eq!(bad_mode_create, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, created) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "letterDate": "2026-11-19",
            "subject": "  Pemberitahuan Ujian  ",
            "recipientHtml": "<p>Yth.</p><script>alert(1)</script>",
            "bodyHtml": "<p>Isi surat</p><iframe src=\"https://evil.test\"></iframe>"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let data = &created["data"];
    assert_eq!(data.as_object().map(serde_json::Map::len), Some(46));
    assert_eq!(data["status"], "DRAFT");
    assert_eq!(data["mode"], "COMPOSED");
    assert_eq!(data["sequenceNumber"], Value::Null);
    assert_eq!(data["letterNumber"], Value::Null);
    assert_eq!(data["hijriDateText"], "9 Jumadil Akhir 1448 H");
    assert!(!str_field(data, "recipientHtml")?.contains("<script"));
    assert!(!str_field(data, "bodyHtml")?.contains("<iframe"));
    Ok(str_field(data, "id")?.to_owned())
}

async fn assert_draft_mutations_and_delete(
    h: &TestHarness,
    draft_id: &str,
    sket_id: Uuid,
) -> TestResult {
    let uri = format!("/correspondence/outgoing-letters/{draft_id}");
    assert_err_code(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "mode": "RESERVED_ONLY" })),
        StatusCode::BAD_REQUEST,
        "LETTER_MODE_INVALID",
    )
    .await?;
    let (bad_subj, _) = send_json(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "subject": "   " })),
    )
    .await?;
    assert_eq!(bad_subj, StatusCode::BAD_REQUEST);
    let (ok_patch, patched) = send_json(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "categoryId": sket_id, "letterDate": "2026-12-01" })),
    )
    .await?;
    assert_eq!(ok_patch, StatusCode::OK);
    assert_eq!(patched["data"]["categoryId"], sket_id.to_string());
    assert_eq!(patched["data"]["hijriDateText"], "21 Jumadil Akhir 1448 H");
    assert_err_code(
        &h.app,
        Method::POST,
        &format!("{uri}/void"),
        "staff",
        Some(json!({ "voidReason": "Batal" })),
        StatusCode::CONFLICT,
        "LETTER_STATUS_INVALID",
    )
    .await?;
    let (del_st, _) = send_json(&h.app, Method::DELETE, &uri, "staff", None).await?;
    assert_eq!(del_st, StatusCode::NO_CONTENT);
    let (gone_st, _) = send_json(&h.app, Method::GET, &uri, "staff", None).await?;
    assert_eq!(gone_st, StatusCode::NOT_FOUND);
    Ok(())
}

async fn create_reserved_skep_and_check_locks(
    h: &TestHarness,
    skep_id: Uuid,
    spem_id: Uuid,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let (res_st, reserved) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters/reserve",
        "staff",
        Some(json!({ "categoryId": skep_id, "letterDate": "2026-11-19", "subject": "" })),
    )
    .await?;
    assert_eq!(res_st, StatusCode::CREATED);
    assert_eq!(reserved["data"]["status"], "RESERVED");
    assert_eq!(reserved["data"]["mode"], "RESERVED_ONLY");
    assert_eq!(reserved["data"]["layoutType"], "DECREE");
    let id = str_field(&reserved["data"], "id")?.to_owned();
    let num = str_field(&reserved["data"], "letterNumber")?.to_owned();
    assert_eq!(num, "001/PPI-MTs/SKep/XI/2026");

    let uri = format!("/correspondence/outgoing-letters/{id}");
    assert_err_code(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "categoryId": spem_id })),
        StatusCode::CONFLICT,
        "LETTER_CATEGORY_LOCKED",
    )
    .await?;
    assert_err_code(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "letterDate": "2027-01-05" })),
        StatusCode::CONFLICT,
        "LETTER_YEAR_LOCKED",
    )
    .await?;
    assert_err_code(
        &h.app,
        Method::DELETE,
        &uri,
        "staff",
        None,
        StatusCode::CONFLICT,
        "LETTER_STATUS_INVALID",
    )
    .await?;
    Ok((id, num))
}

async fn patch_ok(app: &Router, uri: &str, body: Value) -> TestResult {
    let (status, _) = send_json(app, Method::PATCH, uri, "staff", Some(body)).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}

async fn assert_issue_guards(h: &TestHarness, uri: &str, signer_id: Uuid) -> TestResult {
    let issue_uri = format!("{uri}/issue");
    assert_err_code(
        &h.app,
        Method::POST,
        &issue_uri,
        "staff",
        None,
        StatusCode::BAD_REQUEST,
        "LETTER_MODE_INVALID",
    )
    .await?;
    patch_ok(
        &h.app,
        uri,
        json!({ "mode": "COMPOSED", "subject": "SK Panitia" }),
    )
    .await?;
    assert_err_code(
        &h.app,
        Method::POST,
        &issue_uri,
        "staff",
        None,
        StatusCode::BAD_REQUEST,
        "SIGNER_REQUIRED",
    )
    .await?;
    patch_ok(&h.app, uri, json!({ "signerId": signer_id })).await?;
    assert_err_code(
        &h.app,
        Method::POST,
        &issue_uri,
        "staff",
        None,
        StatusCode::BAD_REQUEST,
        "DECREE_SECTIONS_INVALID",
    )
    .await
}

async fn assert_issue_guards_and_complete(
    h: &TestHarness,
    id: &str,
    reserved_num: &str,
    signer_id: Uuid,
) -> TestResult {
    let uri = format!("/correspondence/outgoing-letters/{id}");
    assert_issue_guards(h, &uri, signer_id).await?;
    let (p3, _) = send_json(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "decreeSections": valid_decree_json() })),
    )
    .await?;
    assert_eq!(p3, StatusCode::OK);
    let (ok_st, issued) =
        send_json(&h.app, Method::POST, &format!("{uri}/issue"), "staff", None).await?;
    assert_eq!(ok_st, StatusCode::OK);
    assert_eq!(issued["data"]["status"], "ISSUED");
    assert_eq!(issued["data"]["sequenceNumber"], 1);
    assert_eq!(issued["data"]["letterNumber"], reserved_num);
    assert_eq!(
        issued["data"]["letterheadSnapshot"]["institutionCode"],
        "PPI-MTs"
    );
    assert_eq!(
        issued["data"]["signerSnapshot"]["name"],
        "H. Ahmad Fauzi, S.Pd.I."
    );
    assert_eq!(issued["data"]["issuedById"], h.actor_id.to_string());
    Ok(())
}

async fn assert_attachment_pdf_download(
    app: &Router,
    uri: &str,
    expected_name: &str,
    expected_bytes: &[u8],
) -> TestResult {
    let (status, headers, bytes) = send_download(app, uri, "read-only").await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, expected_bytes);
    assert_eq!(
        headers
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some(format!("attachment; filename=\"{expected_name}\"").as_str())
    );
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
    Ok(())
}

async fn assert_archive_upload_download_replace(h: &TestHarness, id: &str) -> TestResult {
    let archive_uri = format!("/correspondence/outgoing-letters/{id}/archive-file");
    let (up1, first_resp) = send_upload(
        &h.app,
        &archive_uri,
        "staff",
        "arsip-v1.pdf",
        "application/pdf",
        SAMPLE_PDF_V1,
    )
    .await?;
    assert_eq!(up1, StatusCode::OK);
    let key1 = str_field(&first_resp["data"], "archiveFileStorageKey")?.to_owned();
    assert!(key1.starts_with(&format!("correspondence/outgoing/{id}-")));

    assert_attachment_pdf_download(&h.app, &archive_uri, "arsip-v1.pdf", SAMPLE_PDF_V1).await?;

    let (up2, second_resp) = send_upload(
        &h.app,
        &archive_uri,
        "staff",
        "arsip-v2.pdf",
        "application/pdf",
        SAMPLE_PDF_V2,
    )
    .await?;
    assert_eq!(up2, StatusCode::OK);
    let key2 = str_field(&second_resp["data"], "archiveFileStorageKey")?.to_owned();
    assert_ne!(key1, key2);
    assert!(!h.storage.contains(&key1).await);
    assert!(h.storage.contains(&key2).await);
    assert!(h.storage.deleted_keys().await.contains(&key1));
    Ok(())
}

async fn assert_issued_immutable_and_archive(h: &TestHarness, id: &str) -> TestResult {
    let uri = format!("/correspondence/outgoing-letters/{id}");
    assert_err_code(
        &h.app,
        Method::PATCH,
        &uri,
        "staff",
        Some(json!({ "subject": "Diubah" })),
        StatusCode::CONFLICT,
        "LETTER_IMMUTABLE",
    )
    .await?;
    assert_err_code(
        &h.app,
        Method::DELETE,
        &uri,
        "staff",
        None,
        StatusCode::CONFLICT,
        "LETTER_STATUS_INVALID",
    )
    .await?;
    assert_err_code(
        &h.app,
        Method::POST,
        &format!("{uri}/issue"),
        "staff",
        None,
        StatusCode::CONFLICT,
        "LETTER_STATUS_INVALID",
    )
    .await?;
    assert_archive_upload_download_replace(h, id).await
}

async fn assert_void_locks_and_duplicate(h: &TestHarness, uri: &str) -> TestResult {
    assert_err_code(
        &h.app,
        Method::PATCH,
        uri,
        "staff",
        Some(json!({ "notes": "blocked" })),
        StatusCode::CONFLICT,
        "LETTER_IMMUTABLE",
    )
    .await?;
    let (arch_st, arch_err) = send_upload(
        &h.app,
        &format!("{uri}/archive-file"),
        "staff",
        "blocked.pdf",
        "application/pdf",
        SAMPLE_PDF_V1,
    )
    .await?;
    assert_eq!(arch_st, StatusCode::CONFLICT);
    assert_eq!(arch_err["code"], "LETTER_STATUS_INVALID");
    assert_err_code(
        &h.app,
        Method::POST,
        &format!("{uri}/void"),
        "staff",
        Some(json!({ "voidReason": "double void" })),
        StatusCode::CONFLICT,
        "LETTER_STATUS_INVALID",
    )
    .await?;
    let (dup_st, dup) = send_json(
        &h.app,
        Method::POST,
        &format!("{uri}/duplicate"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(dup_st, StatusCode::CREATED);
    assert_eq!(dup["data"]["status"], "DRAFT");
    assert_eq!(dup["data"]["sequenceNumber"], Value::Null);
    assert_eq!(dup["data"]["letterheadSnapshot"], Value::Null);
    assert_eq!(dup["data"]["archiveFileStorageKey"], Value::Null);
    assert_eq!(dup["data"]["voidReason"], Value::Null);
    Ok(())
}

async fn assert_void_and_duplicate_clears_state(h: &TestHarness, id: &str) -> TestResult {
    let uri = format!("/correspondence/outgoing-letters/{id}");
    let (blank_void, _) = send_json(
        &h.app,
        Method::POST,
        &format!("{uri}/void"),
        "staff",
        Some(json!({ "voidReason": "   " })),
    )
    .await?;
    assert_eq!(blank_void, StatusCode::BAD_REQUEST);

    let (void_ok, voided) = send_json(
        &h.app,
        Method::POST,
        &format!("{uri}/void"),
        "staff",
        Some(json!({ "voidReason": "  Salah tanggal kegiatan  " })),
    )
    .await?;
    assert_eq!(void_ok, StatusCode::OK);
    assert_eq!(voided["data"]["status"], "VOID");
    assert_eq!(voided["data"]["voidReason"], "Salah tanggal kegiatan");
    assert_eq!(voided["data"]["voidedById"], h.actor_id.to_string());
    assert_void_locks_and_duplicate(h, &uri).await
}

async fn assert_draft_lifecycle(h: &TestHarness, spem_id: Uuid, sket_id: Uuid) -> TestResult {
    let draft_id = create_sanitized_draft(h, spem_id).await?;
    assert_draft_mutations_and_delete(h, &draft_id, sket_id).await
}

async fn assert_reserved_to_issued(
    h: &TestHarness,
    skep_id: Uuid,
    spem_id: Uuid,
    signer_id: Uuid,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let (id, num) = create_reserved_skep_and_check_locks(h, skep_id, spem_id).await?;
    assert_issue_guards_and_complete(h, &id, &num, signer_id).await?;
    Ok((id, num))
}

async fn assert_issued_archive_and_void(h: &TestHarness, id: &str) -> TestResult {
    assert_issued_immutable_and_archive(h, id).await?;
    assert_void_and_duplicate_clears_state(h, id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn lifecycle_invariants_draft_reserved_issued_void(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;
    let sket_id = seeded_category_id(&pool, "SKet").await?;
    let skep_id = seeded_category_id(&pool, "SKep").await?;
    let signer_id = create_active_signer(&h.app).await?;

    assert_draft_lifecycle(&h, spem_id, sket_id).await?;
    let (id, _num) = assert_reserved_to_issued(&h, skep_id, spem_id, signer_id).await?;
    assert_issued_archive_and_void(&h, &id).await?;

    let (res_only_status, res_only) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters/reserve",
        "staff",
        Some(json!({ "categoryId": spem_id })),
    )
    .await?;
    assert_eq!(res_only_status, StatusCode::CREATED);
    let res_only_id = str_field(&res_only["data"], "id")?;
    let (dup_res_status, dup_res) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{res_only_id}/duplicate"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(dup_res_status, StatusCode::CREATED);
    assert_eq!(dup_res["data"]["mode"], "COMPOSED");
    assert_eq!(dup_res["data"]["status"], "DRAFT");

    let audits = h.audit_log.actions().await;
    assert!(audits.contains(&(
        "correspondence-letters.create".to_owned(),
        "outgoing_letter".to_owned()
    )));
    assert!(audits.contains(&(
        "correspondence-letters.reserve".to_owned(),
        "outgoing_letter".to_owned()
    )));
    assert!(audits.contains(&(
        "correspondence-letters.issue".to_owned(),
        "outgoing_letter".to_owned()
    )));
    assert!(audits.contains(&(
        "correspondence-letters.void".to_owned(),
        "outgoing_letter".to_owned()
    )));
    assert!(audits.contains(&(
        "correspondence-letters.duplicate".to_owned(),
        "outgoing_letter".to_owned()
    )));
    assert!(audits.contains(&(
        "correspondence-letters.archive-upload".to_owned(),
        "outgoing_letter".to_owned()
    )));
    assert!(audits.contains(&(
        "correspondence-letters.delete".to_owned(),
        "outgoing_letter".to_owned()
    )));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn digital_signature_guard_allows_permission_and_super_admin_and_blocks_others(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;
    let signer_id = create_active_signer(&h.app).await?;

    let digital_payload = json!({
        "categoryId": spem_id,
        "letterDate": "2026-11-19",
        "subject": "Surat TTD Digital",
        "signerId": signer_id,
        "useDigitalSignature": true,
        "useDigitalStamp": true
    });

    let (staff_create, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(digital_payload.clone()),
    )
    .await?;
    assert_eq!(staff_create, StatusCode::FORBIDDEN);

    let (signer_create, signer_doc) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "signer",
        Some(digital_payload.clone()),
    )
    .await?;
    assert_eq!(signer_create, StatusCode::CREATED);
    let signer_doc_id = str_field(&signer_doc["data"], "id")?.to_owned();

    let (sa_create, sa_doc) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "super-admin",
        Some(digital_payload),
    )
    .await?;
    assert_eq!(sa_create, StatusCode::CREATED);
    let sa_doc_id = str_field(&sa_doc["data"], "id")?.to_owned();

    let (staff_patch_keep, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/outgoing-letters/{signer_doc_id}"),
        "staff",
        Some(json!({ "useDigitalSignature": true })),
    )
    .await?;
    assert_eq!(staff_patch_keep, StatusCode::FORBIDDEN);

    let (sa_patch, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/outgoing-letters/{sa_doc_id}"),
        "super-admin",
        Some(json!({ "useDigitalSignature": true, "subject": "SA Updated" })),
    )
    .await?;
    assert_eq!(sa_patch, StatusCode::OK);

    let (staff_issue, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{signer_doc_id}/issue"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(staff_issue, StatusCode::FORBIDDEN);

    let (signer_issue, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{signer_doc_id}/issue"),
        "signer",
        None,
    )
    .await?;
    assert_eq!(signer_issue, StatusCode::OK);

    let (sa_issue, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{sa_doc_id}/issue"),
        "super-admin",
        None,
    )
    .await?;
    assert_eq!(sa_issue, StatusCode::OK);

    let (dup_staff_s, dup_staff) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{signer_doc_id}/duplicate"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(dup_staff_s, StatusCode::CREATED);
    assert_eq!(dup_staff["data"]["useDigitalSignature"], false);
    assert_eq!(dup_staff["data"]["useDigitalStamp"], false);

    let (dup_signer_s, dup_signer) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{signer_doc_id}/duplicate"),
        "signer",
        None,
    )
    .await?;
    assert_eq!(dup_signer_s, StatusCode::CREATED);
    assert_eq!(dup_signer["data"]["useDigitalSignature"], true);
    assert_eq!(dup_signer["data"]["useDigitalStamp"], true);

    let (dup_sa_s, dup_sa) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{signer_doc_id}/duplicate"),
        "super-admin",
        None,
    )
    .await?;
    assert_eq!(dup_sa_s, StatusCode::CREATED);
    assert_eq!(dup_sa["data"]["useDigitalSignature"], true);
    assert_eq!(dup_sa["data"]["useDigitalStamp"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn jakarta_midnight_boundary_sets_next_year_sequence(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;

    let before_midnight = Utc
        .with_ymd_and_hms(2026, 12, 31, 16, 59, 59)
        .single()
        .ok_or("invalid utc")?;
    let after_midnight = Utc
        .with_ymd_and_hms(2026, 12, 31, 17, 30, 0)
        .single()
        .ok_or("invalid utc")?;

    let date_2026 = resolve_letter_date(None, before_midnight, Jakarta);
    let date_2027 = resolve_letter_date(None, after_midnight, Jakarta);
    assert_eq!(
        date_2026,
        NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("date")?
    );
    assert_eq!(
        date_2027,
        NaiveDate::from_ymd_opt(2027, 1, 1).ok_or("date")?
    );

    let (s1, b1) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters/reserve",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "letterDate": date_2026.to_string(),
            "subject": "Akhir 2026"
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(b1["data"]["letterYear"], 2026);
    assert_eq!(b1["data"]["sequenceNumber"], 1);
    assert_eq!(b1["data"]["letterNumber"], "001/PPI-MTs/SPem/XII/2026");

    let (s2, b2) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters/reserve",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "letterDate": date_2027.to_string(),
            "subject": "Awal 2027"
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    assert_eq!(b2["data"]["letterDate"], "2027-01-01");
    assert_eq!(b2["data"]["letterYear"], 2027);
    assert_eq!(b2["data"]["sequenceNumber"], 1);
    assert_eq!(b2["data"]["letterNumber"], "001/PPI-MTs/SPem/I/2027");
    Ok(())
}

async fn upload_all_assets(app: &Router, signer_id: Uuid, bytes: &[u8]) -> TestResult {
    for slot in ["logo", "stamp", "basmalah"] {
        let (st, _) = send_upload(
            app,
            &format!("/correspondence/settings/assets/{slot}"),
            "staff",
            &format!("{slot}.png"),
            "image/png",
            bytes,
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
    }
    let (sig_st, _) = send_upload(
        app,
        &format!("/correspondence/signers/{signer_id}/signature"),
        "staff",
        "sig.png",
        "image/png",
        bytes,
    )
    .await?;
    assert_eq!(sig_st, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn snapshot_asset_reads_frozen_keys_for_issued_and_live_keys_for_draft(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;
    let signer_id = create_active_signer(&h.app).await?;

    upload_all_assets(&h.app, signer_id, SAMPLE_PNG_V1).await?;

    let (draft_st, draft_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "subject": "Draft Asset",
            "signerId": signer_id
        })),
    )
    .await?;
    assert_eq!(draft_st, StatusCode::CREATED);
    let draft_id = str_field(&draft_body["data"], "id")?.to_owned();

    let (issued_st, issued_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "subject": "Issued Asset",
            "signerId": signer_id,
            "issueImmediately": true
        })),
    )
    .await?;
    assert_eq!(issued_st, StatusCode::CREATED);
    let issued_id = str_field(&issued_body["data"], "id")?.to_owned();

    upload_all_assets(&h.app, signer_id, SAMPLE_PNG_V2).await?;

    for slot in ["logo", "stamp", "basmalah", "signature"] {
        let (st_d, hdr_d, bytes_d) = send_download(
            &h.app,
            &format!("/correspondence/outgoing-letters/{draft_id}/snapshot-asset/{slot}"),
            "read-only",
        )
        .await?;
        assert_eq!(st_d, StatusCode::OK);
        assert_eq!(bytes_d, SAMPLE_PNG_V2);
        assert!(hdr_d.get(CONTENT_DISPOSITION).is_none());
        assert_eq!(
            hdr_d
                .get(X_CONTENT_TYPE_OPTIONS)
                .and_then(|v| v.to_str().ok()),
            Some("nosniff")
        );

        let (st_i, _, bytes_i) = send_download(
            &h.app,
            &format!("/correspondence/outgoing-letters/{issued_id}/snapshot-asset/{slot}"),
            "read-only",
        )
        .await?;
        assert_eq!(st_i, StatusCode::OK);
        assert_eq!(bytes_i, SAMPLE_PNG_V1);
    }

    let (bad_slot, _, _) = send_download(
        &h.app,
        &format!("/correspondence/outgoing-letters/{issued_id}/snapshot-asset/unknown"),
        "read-only",
    )
    .await?;
    assert_eq!(bad_slot, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn pagination_sort_tie_breaker_is_deterministic_by_id_asc(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;

    let mut inserted_ids = Vec::new();
    for idx in 0..12 {
        let (st, body) = send_json(
            &h.app,
            Method::POST,
            "/correspondence/outgoing-letters",
            "staff",
            Some(json!({
                "categoryId": spem_id,
                "letterDate": "2026-11-19",
                "subject": format!("Tie Test {idx}"),
                "recipientSummary": if idx == 0 { "Khusus_50%Target" } else { "Umum" }
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
        inserted_ids.push(Uuid::parse_str(str_field(&body["data"], "id")?)?);
    }
    sqlx::query("UPDATE outgoing_letters SET created_at = TIMESTAMPTZ '2026-11-19T00:00:00Z'")
        .execute(&pool)
        .await?;

    inserted_ids.sort();

    let (def_st, def_body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/outgoing-letters",
        "read-only",
        None,
    )
    .await?;
    assert_eq!(def_st, StatusCode::OK);
    assert_eq!(def_body["meta"]["page"], 1);
    assert_eq!(def_body["meta"]["limit"], 10);
    assert_eq!(def_body["meta"]["total"], 12);
    assert_eq!(array_field(&def_body, "data")?.len(), 10);

    let (clamp_st, clamp_body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/outgoing-letters?page=0&limit=500",
        "read-only",
        None,
    )
    .await?;
    assert_eq!(clamp_st, StatusCode::OK);
    assert_eq!(clamp_body["meta"]["page"], 1);
    assert_eq!(clamp_body["meta"]["limit"], 100);

    let mut paged_ids = Vec::new();
    for page in 1..=3 {
        let (st, body) = send_json(
            &h.app,
            Method::GET,
            &format!("/correspondence/outgoing-letters?page={page}&limit=4&sortBy=createdAt&sortOrder=desc"),
            "read-only",
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        for item in array_field(&body, "data")? {
            paged_ids.push(Uuid::parse_str(str_field(item, "id")?)?);
        }
    }
    assert_eq!(paged_ids, inserted_ids);

    let (search_st, search_body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/outgoing-letters?search=Khusus_50%25Target",
        "read-only",
        None,
    )
    .await?;
    assert_eq!(search_st, StatusCode::OK);
    assert_eq!(search_body["meta"]["total"], 1);
    assert_eq!(array_field(&search_body, "data")?.len(), 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn external_upload_immediate_issue_rejects_missing_or_deleted_signer_without_burning_sequence(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;
    let signer_id = create_active_signer(&h.app).await?;

    let (missing_st, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "mode": "EXTERNAL_UPLOAD",
            "letterDate": "2026-11-19",
            "subject": "Eksternal Signer Hilang",
            "signerId": Uuid::new_v4(),
            "issueImmediately": true
        })),
    )
    .await?;
    assert_eq!(missing_st, StatusCode::NOT_FOUND);

    let (draft_st, draft_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "mode": "EXTERNAL_UPLOAD",
            "letterDate": "2026-11-19",
            "subject": "Draft Eksternal",
            "signerId": signer_id
        })),
    )
    .await?;
    assert_eq!(draft_st, StatusCode::CREATED);
    let draft_id = str_field(&draft_body["data"], "id")?.to_owned();

    let (del_signer_st, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/correspondence/signers/{signer_id}"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(del_signer_st, StatusCode::NO_CONTENT);

    let (deleted_st, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "mode": "EXTERNAL_UPLOAD",
            "letterDate": "2026-11-19",
            "subject": "Eksternal Signer Terhapus",
            "signerId": signer_id,
            "issueImmediately": true
        })),
    )
    .await?;
    assert_eq!(deleted_st, StatusCode::NOT_FOUND);

    let (issue_deleted_st, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/outgoing-letters/{draft_id}/issue"),
        "staff",
        None,
    )
    .await?;
    assert_eq!(issue_deleted_st, StatusCode::NOT_FOUND);

    let counter: Option<i32> = sqlx::query_scalar(
        "SELECT last_number FROM letter_sequence_counters WHERE category_id = $1 AND year = 2026",
    )
    .bind(spem_id)
    .fetch_optional(&pool)
    .await?;
    assert_eq!(counter, None);

    let (ok_st, ok_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/outgoing-letters",
        "staff",
        Some(json!({
            "categoryId": spem_id,
            "mode": "EXTERNAL_UPLOAD",
            "letterDate": "2026-11-19",
            "subject": "Eksternal Tanpa Signer",
            "issueImmediately": true
        })),
    )
    .await?;
    assert_eq!(ok_st, StatusCode::CREATED);
    assert_eq!(ok_body["data"]["sequenceNumber"], 1);
    assert_eq!(ok_body["data"]["signerSnapshot"], Value::Null);
    Ok(())
}
