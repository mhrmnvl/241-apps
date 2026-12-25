use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::header::{
    AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Method, Request, StatusCode};
use correspondence_service::clients::LookupOutcome;
use correspondence_service::clients::academic_lookup::{
    AcademicLookupPort, AcademicYearSummary, ClassroomDetail,
};
use correspondence_service::clients::employee_lookup::{EmployeeDirectoryRow, EmployeeLookupPort};
use correspondence_service::clients::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use correspondence_service::clients::student_lookup::{StudentLookupPort, StudentRef};
use correspondence_service::modules::settings::{self, get_or_bootstrap_setting};
use correspondence_service::modules::signers::{self, find_signer_by_id};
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

const SAMPLE_PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
const SAMPLE_PNG_ALT: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 5, 6, 7, 8];
const BOUNDARY: &str = "----correspondence-test-boundary";

#[derive(Default)]
struct FakeStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    put_keys: Mutex<Vec<String>>,
    deleted_keys: Mutex<Vec<String>>,
}

impl FakeStorage {
    async fn contains(&self, key: &str) -> bool {
        self.objects.lock().await.contains_key(key)
    }

    async fn len(&self) -> usize {
        self.objects.lock().await.len()
    }

    async fn put_count(&self) -> usize {
        self.put_keys.lock().await.len()
    }

    async fn deleted_keys(&self) -> Vec<String> {
        self.deleted_keys.lock().await.clone()
    }
}

#[async_trait]
impl ObjectStoragePort for FakeStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.put_keys.lock().await.push(key.to_owned());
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
    actor_id: Uuid,
}

#[async_trait]
impl IdentityPort for FakeIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let permissions = match access_token {
            "manage" => vec![
                "correspondence-settings.read".to_owned(),
                "correspondence-settings.manage".to_owned(),
            ],
            "read-letters" => vec!["correspondence-letters.read".to_owned()],
            "no-perm" => Vec::new(),
            _ => return Ok(None),
        };
        Ok(Some(Identity {
            user_id: self.actor_id.to_string(),
            username: "tu@mts241.sch.id".to_owned(),
            session_id: "sess-1".to_owned(),
            roles: Vec::new(),
            permissions,
        }))
    }
}

struct FakeIdentityLookup {
    profile: Mutex<LookupOutcome<Option<SchoolProfileRef>>>,
}

impl FakeIdentityLookup {
    fn new(outcome: LookupOutcome<Option<SchoolProfileRef>>) -> Self {
        Self {
            profile: Mutex::new(outcome),
        }
    }

    async fn set(&self, outcome: LookupOutcome<Option<SchoolProfileRef>>) {
        *self.profile.lock().await = outcome;
    }
}

#[async_trait]
impl IdentityLookupPort for FakeIdentityLookup {
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>> {
        self.profile.lock().await.clone()
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>> {
        LookupOutcome::ok(HashMap::new())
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

struct StubAcademicLookup;

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<AcademicYearSummary>> {
        LookupOutcome::ok(None)
    }

    async fn list_classrooms(&self, _year: Uuid) -> LookupOutcome<Vec<ClassroomDetail>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct StubEmployeeLookup;

#[async_trait]
impl EmployeeLookupPort for StubEmployeeLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct StubStudentLookup;

#[async_trait]
impl StudentLookupPort for StubStudentLookup {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentRef>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct TestHarness {
    actor_id: Uuid,
    state: CorrespondenceState,
    app: Router,
    storage: Arc<FakeStorage>,
    identity_lookup: Arc<FakeIdentityLookup>,
    audit_log: Arc<FakeAuditLog>,
}

impl TestHarness {
    fn new(pool: PgPool, profile: LookupOutcome<Option<SchoolProfileRef>>) -> Self {
        let actor_id = Uuid::new_v4();
        let storage = Arc::new(FakeStorage::default());
        let identity_lookup = Arc::new(FakeIdentityLookup::new(profile));
        let audit_log = Arc::new(FakeAuditLog::default());
        let state = CorrespondenceState {
            pool,
            tz: jakarta_tz(),
            provisioning_token: "test-prov".to_owned(),
            identity: Arc::new(FakeIdentityPort { actor_id }),
            audit_log: audit_log.clone(),
            storage: storage.clone(),
            identity_lookup: identity_lookup.clone(),
            academic_lookup: Arc::new(StubAcademicLookup),
            employee_lookup: Arc::new(StubEmployeeLookup),
            student_lookup: Arc::new(StubStudentLookup),
        };
        let upload_routes = settings::upload_router()
            .merge(signers::upload_router())
            .layer(DefaultBodyLimit::max(6 * 1024 * 1024));
        let app = settings::router()
            .merge(signers::router())
            .merge(upload_routes)
            .with_state(state.clone());
        Self {
            actor_id,
            state,
            app,
            storage,
            identity_lookup,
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
        serde_json::from_slice(&bytes)?
    };
    Ok((status, json))
}

fn multipart_body(filename: &str, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
    out.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\n\
             Content-Type: image/png\r\n\r\n"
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
        .body(Body::from(multipart_body(filename, bytes)))?;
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

async fn insert_outgoing_letter_with_snapshots(
    pool: &PgPool,
    actor_id: Uuid,
    letterhead_snapshot: Option<Value>,
    signer_snapshot: Option<Value>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    let category_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM letter_categories WHERE code = 'SPem' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query_scalar(
        "INSERT INTO outgoing_letters (
            category_id, mode, status, layout_type, letter_year, letter_date,
            city, subject, letterhead_snapshot, signer_snapshot, created_by_id, deleted_at
         ) VALUES (
            $1, 'COMPOSED', 'ISSUED', 'FORMAL_LETTER', 2026, DATE '2026-12-08',
            'Bandung', 'Snapshot Test', $2, $3, $4,
            CASE WHEN $5 THEN now() ELSE NULL END
         )
         RETURNING id",
    )
    .bind(category_id)
    .bind(letterhead_snapshot)
    .bind(signer_snapshot)
    .bind(actor_id)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

fn school() -> LookupOutcome<Option<SchoolProfileRef>> {
    school_at("Jl. Madrasah No. 1 Garut", Some("0262-123456"))
}

fn school_at(address: &str, phone: Option<&str>) -> LookupOutcome<Option<SchoolProfileRef>> {
    LookupOutcome::ok(Some(SchoolProfileRef {
        name: "MTs Persis 241 Al-Ikhlash Garut".to_owned(),
        address: Some(address.to_owned()),
        phone: phone.map(str::to_owned),
        email: Some("info@mts241.sch.id".to_owned()),
        nsm: Some("121232050001".to_owned()),
        npsn: Some("20277777".to_owned()),
    }))
}

fn str_field<'a>(val: &'a Value, field: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    val.get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {field}").into())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_setting_shows_the_contact_data_of_the_school_unit(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone(), school());
    sqlx::query("DELETE FROM correspondence_settings WHERE key = 'default'")
        .execute(&pool)
        .await?;

    let uri = "/correspondence/settings";
    let (status, body) = send_json(&h.app, Method::GET, uri, "read-letters", None).await?;
    assert_eq!(status, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["institutionCode"], "PPI-MTs");
    assert_eq!(data["defaultCity"], "Bandung");
    assert_eq!(data["institutionTitle"], "MTs Persis 241 Al-Ikhlash Garut");
    assert_eq!(data["addressLines"], "Jl. Madrasah No. 1 Garut");
    assert_eq!(data["phone"], "0262-123456");
    assert_eq!(data["email"], "info@mts241.sch.id");
    assert_eq!(data["accreditationBar"], "NSM: 121232050001");
    assert_eq!(data["logoStorageKey"], Value::Null);
    assert_eq!(data["updatedById"], Value::Null);

    sqlx::query("DELETE FROM correspondence_settings WHERE key = 'default'")
        .execute(&pool)
        .await?;
    let (first, second) = tokio::join!(
        get_or_bootstrap_setting(&h.state),
        get_or_bootstrap_setting(&h.state)
    );
    let (first, second) = (first?, second?);
    assert_eq!(first.id, second.id);
    assert_eq!(
        first.default_number_pattern,
        "{seq}/{inst}/{code}/{romanMonth}/{year}"
    );

    let moved = school_at("Jl. Baru No. 9 Garut", None);
    h.identity_lookup.set(moved).await;
    let changed = get_or_bootstrap_setting(&h.state).await?;
    assert_eq!(changed.address_lines, "Jl. Baru No. 9 Garut");
    assert_eq!(changed.phone, None);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_setting_is_refused_without_a_school_unit(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool, LookupOutcome::degraded(None));
    let uri = "/correspondence/settings";
    let (down, body) = send_json(&h.app, Method::GET, uri, "read-letters", None).await?;
    assert_eq!(down, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "UPSTREAM_UNREACHABLE");

    h.identity_lookup.set(LookupOutcome::ok(None)).await;
    let (missing, body) = send_json(&h.app, Method::GET, uri, "read-letters", None).await?;
    assert_eq!(missing, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "SCHOOL_UNIT_NOT_SET_UP");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn update_setting_trims_and_clears_blank_optional_fields(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool, school());

    let (forbidden, _) = send_json(
        &h.app,
        Method::PUT,
        "/correspondence/settings",
        "read-letters",
        Some(json!({ "institutionCode": "MTs-241" })),
    )
    .await?;
    assert_eq!(forbidden, StatusCode::FORBIDDEN);

    let (bad, _) = send_json(
        &h.app,
        Method::PUT,
        "/correspondence/settings",
        "manage",
        Some(json!({ "institutionCode": "   " })),
    )
    .await?;
    assert_eq!(bad, StatusCode::BAD_REQUEST);

    let (status, body) = send_json(
        &h.app,
        Method::PUT,
        "/correspondence/settings",
        "manage",
        Some(json!({
            "institutionCode": "  MTs-241  ",
            "defaultCity": "  Garut  ",
            "accreditationBar": "  Terakreditasi A  "
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["institutionCode"], "MTs-241");
    assert_eq!(body["data"]["defaultCity"], "Garut");
    assert_eq!(body["data"]["phone"], "0262-123456");
    assert_eq!(body["data"]["accreditationBar"], "Terakreditasi A");
    assert_eq!(body["data"]["updatedById"], h.actor_id.to_string());

    let (status, cleared) = send_json(
        &h.app,
        Method::PUT,
        "/correspondence/settings",
        "manage",
        Some(json!({
            "accreditationBar": ""
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cleared["data"]["institutionCode"], "MTs-241");
    assert_eq!(cleared["data"]["defaultCity"], "Garut");
    assert_eq!(cleared["data"]["accreditationBar"], Value::Null);

    let audits = h.audit_log.actions().await;
    assert_eq!(
        audits,
        vec![
            (
                "correspondence-settings.update".to_owned(),
                "correspondence-settings".to_owned()
            ),
            (
                "correspondence-settings.update".to_owned(),
                "correspondence-settings".to_owned()
            ),
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_setting_asset_retains_old_s3_object_when_referenced_by_issued_snapshot_and_deletes_when_unreferenced(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone(), school());

    let (missing, _, _) = send_download(
        &h.app,
        "/correspondence/settings/assets/logo",
        "read-letters",
    )
    .await?;
    assert_eq!(missing, StatusCode::NOT_FOUND);

    let (invalid_slot, _) = send_upload(
        &h.app,
        "/correspondence/settings/assets/invalid",
        "manage",
        "logo.png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(invalid_slot, StatusCode::BAD_REQUEST);

    let (s1, r1) = send_upload(
        &h.app,
        "/correspondence/settings/assets/logo",
        "manage",
        "logo1.png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(s1, StatusCode::OK);
    let key1 = str_field(&r1["data"], "logoStorageKey")?.to_owned();
    assert!(key1.starts_with("correspondence/assets/logo-"));
    assert!(
        std::path::Path::new(&key1)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    );

    assert_inline_png_download(&h.app, "/correspondence/settings/assets/logo", SAMPLE_PNG).await?;

    insert_outgoing_letter_with_snapshots(
        &pool,
        h.actor_id,
        Some(json!({ "logoStorageKey": key1 })),
        None,
        false,
    )
    .await?;

    let (s2, r2) = send_upload(
        &h.app,
        "/correspondence/settings/assets/logo",
        "manage",
        "logo2.png",
        SAMPLE_PNG_ALT,
    )
    .await?;
    assert_eq!(s2, StatusCode::OK);
    let key2 = str_field(&r2["data"], "logoStorageKey")?.to_owned();
    assert_ne!(key1, key2);
    assert!(h.storage.contains(&key1).await);
    assert!(h.storage.contains(&key2).await);

    insert_outgoing_letter_with_snapshots(
        &pool,
        h.actor_id,
        Some(json!({ "logoStorageKey": key2 })),
        None,
        true,
    )
    .await?;

    let (s3, r3) = send_upload(
        &h.app,
        "/correspondence/settings/assets/logo",
        "manage",
        "logo3.png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(s3, StatusCode::OK);
    let key3 = str_field(&r3["data"], "logoStorageKey")?.to_owned();
    assert!(h.storage.contains(&key1).await);
    assert!(!h.storage.contains(&key2).await);
    assert!(h.storage.contains(&key3).await);
    Ok(())
}

async fn install_fail_update_trigger(pool: &PgPool, table: &str) -> Result<(), sqlx::Error> {
    let fn_sql = "CREATE OR REPLACE FUNCTION fail_test_update() RETURNS trigger AS $$ \
                  BEGIN RAISE EXCEPTION 'simulated db failure'; END; $$ LANGUAGE plpgsql";
    sqlx::query(fn_sql).execute(pool).await?;
    let trig_sql = format!(
        "CREATE TRIGGER trg_fail_{table} BEFORE UPDATE ON {table} \
         FOR EACH ROW EXECUTE FUNCTION fail_test_update()"
    );
    sqlx::query(sqlx::AssertSqlSafe(trig_sql))
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_rolls_back_new_s3_object_when_db_update_fails(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone(), school());

    let missing_id = Uuid::new_v4();
    let (not_found, _) = send_upload(
        &h.app,
        &format!("/correspondence/signers/{missing_id}/signature"),
        "manage",
        "sig.png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(not_found, StatusCode::NOT_FOUND);
    assert_eq!(h.storage.put_count().await, 0);

    let (created_status, created) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/signers",
        "manage",
        Some(json!({ "name": "Kepala Madrasah", "title": "Kepala Madrasah" })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let signer_id = str_field(&created["data"], "id")?.to_owned();

    install_fail_update_trigger(&pool, "correspondence_settings").await?;
    let (setting_err, _) = send_upload(
        &h.app,
        "/correspondence/settings/assets/stamp",
        "manage",
        "stamp.png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(setting_err, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(h.storage.len().await, 0);
    assert_eq!(h.storage.deleted_keys().await.len(), 1);
    assert!(h.storage.deleted_keys().await[0].starts_with("correspondence/assets/stamp-"));

    install_fail_update_trigger(&pool, "correspondence_signers").await?;
    let (signer_err, _) = send_upload(
        &h.app,
        &format!("/correspondence/signers/{signer_id}/signature"),
        "manage",
        "sig.png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(signer_err, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(h.storage.len().await, 0);
    assert_eq!(h.storage.deleted_keys().await.len(), 2);
    assert!(
        h.storage.deleted_keys().await[1]
            .starts_with(&format!("correspondence/signatures/{signer_id}-"))
    );
    Ok(())
}

async fn assert_inline_png_download(app: &Router, uri: &str, expected: &[u8]) -> TestResult {
    let (status, headers, body) = send_download(app, uri, "read-letters").await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, expected);
    assert_eq!(
        headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some("image/png")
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
    assert!(headers.get(CONTENT_DISPOSITION).is_none());
    Ok(())
}

async fn upload_sig_key(
    h: &TestHarness,
    uri: &str,
    filename: &str,
    bytes: &[u8],
) -> Result<String, Box<dyn std::error::Error>> {
    let (status, resp) = send_upload(&h.app, uri, "manage", filename, bytes).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(str_field(&resp["data"], "signatureStorageKey")?.to_owned())
}

async fn assert_storage_presence(storage: &FakeStorage, present: &[&str], absent: &[&str]) {
    for key in present {
        assert!(storage.contains(key).await, "expected key {key} present");
    }
    for key in absent {
        assert!(!storage.contains(key).await, "expected key {key} deleted");
    }
}

async fn assert_signer_signature_retention(
    h: &TestHarness,
    pool: &PgPool,
    signer_id: Uuid,
) -> TestResult {
    let uri = format!("/correspondence/signers/{signer_id}/signature");
    let key1 = upload_sig_key(h, &uri, "sig1.png", SAMPLE_PNG).await?;
    assert!(key1.starts_with(&format!("correspondence/signatures/{signer_id}-")));
    assert_inline_png_download(&h.app, &uri, SAMPLE_PNG).await?;

    insert_outgoing_letter_with_snapshots(
        pool,
        h.actor_id,
        None,
        Some(json!({ "signatureStorageKey": key1 })),
        false,
    )
    .await?;

    let key2 = upload_sig_key(h, &uri, "sig2.png", SAMPLE_PNG_ALT).await?;
    assert_storage_presence(&h.storage, &[&key1, &key2], &[]).await;

    let key3 = upload_sig_key(h, &uri, "sig3.png", SAMPLE_PNG).await?;
    assert_storage_presence(&h.storage, &[&key1, &key3], &[&key2]).await;
    Ok(())
}

async fn assert_inactive_default_rejected(h: &TestHarness, default_id: Uuid) -> TestResult {
    let (bad_create, body_a) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/signers",
        "manage",
        Some(json!({
            "name": "Tidak Aktif",
            "title": "Plt.",
            "isActive": false,
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(bad_create, StatusCode::BAD_REQUEST);
    assert_eq!(body_a["code"], "SIGNER_INACTIVE_DEFAULT");

    let (bad_patch, body_b) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/signers/{default_id}"),
        "manage",
        Some(json!({ "isActive": false, "isDefault": true })),
    )
    .await?;
    assert_eq!(bad_patch, StatusCode::BAD_REQUEST);
    assert_eq!(body_b["code"], "SIGNER_INACTIVE_DEFAULT");
    Ok(())
}

async fn assert_deactivate_clears_default(h: &TestHarness, default_id: Uuid) -> TestResult {
    let (status, body) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/signers/{default_id}"),
        "manage",
        Some(json!({ "isActive": false, "nip": "   " })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["isActive"], false);
    assert_eq!(body["data"]["isDefault"], false);
    assert_eq!(body["data"]["nip"], Value::Null);

    let (s_active, active) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/signers",
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(s_active, StatusCode::OK);
    assert_eq!(active["data"].as_array().ok_or("array")?.len(), 1);

    let (s_all, all) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/signers?includeInactive=true",
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(s_all, StatusCode::OK);
    assert_eq!(all["data"].as_array().ok_or("array")?.len(), 2);
    Ok(())
}

async fn assert_soft_delete_allows_new_default(
    h: &TestHarness,
    pool: &PgPool,
    default_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (reactivate, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/signers/{default_id}"),
        "manage",
        Some(json!({ "isActive": true, "isDefault": true })),
    )
    .await?;
    assert_eq!(reactivate, StatusCode::OK);

    let (del_status, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/correspondence/signers/{default_id}"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);
    assert!(find_signer_by_id(pool, default_id).await?.is_none());

    let (new_status, new_def) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/signers",
        "manage",
        Some(json!({
            "name": "Kepala Baru",
            "title": "Kepala Madrasah",
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(new_status, StatusCode::CREATED);
    assert_eq!(new_def["data"]["isDefault"], true);
    Ok(Uuid::parse_str(str_field(&new_def["data"], "id")?)?)
}

async fn assert_signer_deactivation_and_soft_delete(
    h: &TestHarness,
    pool: &PgPool,
    default_id: Uuid,
) -> TestResult {
    assert_inactive_default_rejected(h, default_id).await?;
    assert_deactivate_clears_default(h, default_id).await?;
    let new_id = assert_soft_delete_allows_new_default(h, pool, default_id).await?;
    assert_signer_signature_retention(h, pool, new_id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn signer_single_default_advisory_lock_and_deactivation_rules(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone(), school());

    let req_a = send_json(
        &h.app,
        Method::POST,
        "/correspondence/signers",
        "manage",
        Some(json!({
            "name": "Ustadz Ahmad",
            "title": "Kepala Madrasah",
            "nip": "  19800101  ",
            "isDefault": true
        })),
    );
    let req_b = send_json(
        &h.app,
        Method::POST,
        "/correspondence/signers",
        "manage",
        Some(json!({
            "name": "Ustadz Budi",
            "title": "Wakamad Kurikulum",
            "isDefault": true
        })),
    );
    let (res_a, res_b) = tokio::join!(req_a, req_b);
    let (status_a, _) = res_a?;
    let (status_b, _) = res_b?;
    assert_eq!(status_a, StatusCode::CREATED);
    assert_eq!(status_b, StatusCode::CREATED);

    let (list_status, list_body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/signers",
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(list_status, StatusCode::OK);
    let items = list_body["data"].as_array().ok_or("array")?;
    assert_eq!(items.len(), 2);
    let defaults: Vec<&Value> = items
        .iter()
        .filter(|row| row["isDefault"] == true)
        .collect();
    assert_eq!(defaults.len(), 1);
    assert_eq!(items[0]["isDefault"], true);

    let default_id = Uuid::parse_str(str_field(defaults[0], "id")?)?;
    assert!(find_signer_by_id(&pool, default_id).await?.is_some());
    assert_signer_deactivation_and_soft_delete(&h, &pool, default_id).await
}
