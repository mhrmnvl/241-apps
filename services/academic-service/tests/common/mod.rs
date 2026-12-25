#![allow(
    dead_code,
    reason = "shared test harness helpers used across integration test crates"
)]

mod audit;
mod identity;
pub(crate) mod semester_types;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use academic_service::app::build_router;
use academic_service::clients::employee_lookup::{EmployeeLookupPort, EmployeeRef};
use academic_service::clients::profile_lookup::{ProfileLookupPort, ProfileSummary};
use academic_service::clients::student_lookup::{RolloverCounts, StudentLookupPort, StudentRef};
use academic_service::state::AcademicState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use platform_core::audit_log::AuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::IdentityPort;
use platform_core::time::jakarta_tz;
use serde_json::Value;
use sqlx::PgPool;
use tokio::sync::RwLock;
use tower::ServiceExt;
use uuid::Uuid;

pub(crate) use audit::RecordedAuditLog;
pub(crate) use identity::StubIdentityPort;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) const TEST_PROV_TOKEN: &str = "test-prov-token";

#[derive(Default)]
pub(crate) struct MockProfileLookup {
    profiles: RwLock<HashMap<Uuid, ProfileSummary>>,
    fail_503: AtomicBool,
    calls: AtomicUsize,
}

impl MockProfileLookup {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn insert(&self, profile: ProfileSummary) {
        self.profiles.write().await.insert(profile.user_id, profile);
    }

    pub(crate) fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl ProfileLookupPort for MockProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let guard = self.profiles.read().await;
        let mut out = HashMap::new();
        for id in user_ids {
            if let Some(profile) = guard.get(id) {
                out.insert(*id, profile.clone());
            }
        }
        Ok(out)
    }
}

#[derive(Default)]
pub(crate) struct MockEmployeeLookup {
    by_user: RwLock<HashMap<Uuid, Uuid>>,
    existing: RwLock<HashSet<Uuid>>,
    employees: RwLock<HashMap<Uuid, EmployeeRef>>,
    fail_503: AtomicBool,
    calls: AtomicUsize,
}

impl MockEmployeeLookup {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn insert(&self, employee: EmployeeRef) {
        self.by_user
            .write()
            .await
            .insert(employee.user_id, employee.id);
        self.existing.write().await.insert(employee.id);
        self.employees.write().await.insert(employee.id, employee);
    }

    pub(crate) fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl EmployeeLookupPort for MockEmployeeLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.by_user.read().await.get(&user_id).copied())
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.existing.read().await.contains(&id))
    }

    async fn list_employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let guard = self.employees.read().await;
        Ok(ids.iter().filter_map(|id| guard.get(id).cloned()).collect())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RolloverCall {
    pub source_semester_id: Uuid,
    pub target_semester_id: Uuid,
    pub classroom_id_map: HashMap<Uuid, Uuid>,
}

pub(crate) struct MockStudentLookup {
    by_user: RwLock<HashMap<Uuid, Uuid>>,
    students: RwLock<HashMap<Uuid, StudentRef>>,
    active_classrooms: RwLock<HashMap<Uuid, Uuid>>,
    classroom_counts: RwLock<HashMap<Uuid, i64>>,
    semester_counts: RwLock<HashMap<Uuid, i64>>,
    occupation_counts: RwLock<HashMap<Uuid, i64>>,
    rollover: RwLock<RolloverCounts>,
    rollover_calls: RwLock<Vec<RolloverCall>>,
    fail_503: AtomicBool,
    calls: AtomicUsize,
}

impl Default for MockStudentLookup {
    fn default() -> Self {
        Self {
            by_user: RwLock::new(HashMap::new()),
            students: RwLock::new(HashMap::new()),
            active_classrooms: RwLock::new(HashMap::new()),
            classroom_counts: RwLock::new(HashMap::new()),
            semester_counts: RwLock::new(HashMap::new()),
            occupation_counts: RwLock::new(HashMap::new()),
            rollover: RwLock::new(RolloverCounts {
                created: 0,
                skipped: 0,
            }),
            rollover_calls: RwLock::new(Vec::new()),
            fail_503: AtomicBool::new(false),
            calls: AtomicUsize::new(0),
        }
    }
}

impl MockStudentLookup {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn insert_student(&self, student: StudentRef) {
        self.by_user
            .write()
            .await
            .insert(student.user_id, student.id);
        self.students.write().await.insert(student.id, student);
    }

    pub(crate) async fn set_active_classroom(&self, student_id: Uuid, classroom_id: Uuid) {
        self.active_classrooms
            .write()
            .await
            .insert(student_id, classroom_id);
    }

    pub(crate) async fn set_semester_enrollments(&self, semester_id: Uuid, count: i64) {
        self.semester_counts
            .write()
            .await
            .insert(semester_id, count);
    }

    pub(crate) async fn set_classroom_enrollments(&self, classroom_id: Uuid, count: i64) {
        self.classroom_counts
            .write()
            .await
            .insert(classroom_id, count);
    }

    pub(crate) async fn set_occupation_parents(&self, occupation_id: Uuid, count: i64) {
        self.occupation_counts
            .write()
            .await
            .insert(occupation_id, count);
    }

    pub(crate) async fn set_rollover_counts(&self, counts: RolloverCounts) {
        *self.rollover.write().await = counts;
    }

    pub(crate) async fn rollover_calls(&self) -> Vec<RolloverCall> {
        self.rollover_calls.read().await.clone()
    }

    pub(crate) fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }

    fn record_call(&self) -> Result<(), AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(())
    }
}

#[async_trait]
impl StudentLookupPort for MockStudentLookup {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.record_call()?;
        Ok(self.by_user.read().await.get(&user_id).copied())
    }

    async fn list_students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        self.record_call()?;
        let guard = self.students.read().await;
        Ok(ids.iter().filter_map(|id| guard.get(id).cloned()).collect())
    }

    async fn find_active_classroom_id(&self, student_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.record_call()?;
        Ok(self
            .active_classrooms
            .read()
            .await
            .get(&student_id)
            .copied())
    }

    async fn count_enrollments_by_classroom(&self, classroom_id: Uuid) -> Result<i64, AppError> {
        self.record_call()?;
        Ok(self
            .classroom_counts
            .read()
            .await
            .get(&classroom_id)
            .copied()
            .unwrap_or(0))
    }

    async fn count_enrollments_by_semester(&self, semester_id: Uuid) -> Result<i64, AppError> {
        self.record_call()?;
        Ok(self
            .semester_counts
            .read()
            .await
            .get(&semester_id)
            .copied()
            .unwrap_or(0))
    }

    async fn count_enrollments_by_semesters(
        &self,
        semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError> {
        if semester_ids.is_empty() {
            return Ok(HashMap::new());
        }
        self.record_call()?;
        let guard = self.semester_counts.read().await;
        let mut out = HashMap::new();
        for id in semester_ids {
            if let Some(&count) = guard.get(id) {
                out.insert(*id, count);
            }
        }
        Ok(out)
    }

    async fn rollover_enrollments(
        &self,
        source_semester_id: Uuid,
        target_semester_id: Uuid,
        classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError> {
        self.rollover_calls.write().await.push(RolloverCall {
            source_semester_id,
            target_semester_id,
            classroom_id_map: classroom_id_map.clone(),
        });
        self.record_call()?;
        Ok(*self.rollover.read().await)
    }

    async fn count_parents_by_occupation(&self, occupation_id: Uuid) -> Result<i64, AppError> {
        self.record_call()?;
        Ok(self
            .occupation_counts
            .read()
            .await
            .get(&occupation_id)
            .copied()
            .unwrap_or(0))
    }
}

pub(crate) struct TestApp {
    pub router: Router,
    pub identity: Arc<StubIdentityPort>,
    pub audit_log: Arc<RecordedAuditLog>,
    pub profile_lookup: Arc<MockProfileLookup>,
    pub employee_lookup: Arc<MockEmployeeLookup>,
    pub student_lookup: Arc<MockStudentLookup>,
}

impl TestApp {
    pub(crate) fn new(pool: PgPool) -> Self {
        let identity = Arc::new(StubIdentityPort::new());
        let audit_log = RecordedAuditLog::shared();
        let profile_lookup = Arc::new(MockProfileLookup::new());
        let employee_lookup = Arc::new(MockEmployeeLookup::new());
        let student_lookup = Arc::new(MockStudentLookup::new());
        let state = AcademicState {
            pool,
            tz: jakarta_tz(),
            provisioning_token: TEST_PROV_TOKEN.to_owned(),
            rollover_request_timeout: Duration::from_secs(60),
            identity: Arc::clone(&identity) as Arc<dyn IdentityPort>,
            audit_log: Arc::clone(&audit_log) as Arc<dyn AuditLogClient>,
            profile_lookup: Arc::clone(&profile_lookup) as Arc<dyn ProfileLookupPort>,
            employee_lookup: Arc::clone(&employee_lookup) as Arc<dyn EmployeeLookupPort>,
            student_lookup: Arc::clone(&student_lookup) as Arc<dyn StudentLookupPort>,
        };
        let router = build_router(state);
        Self {
            router,
            identity,
            audit_log,
            profile_lookup,
            employee_lookup,
            student_lookup,
        }
    }

    pub(crate) async fn bearer(
        &self,
        method: Method,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        send_json(&self.router, method, uri, Some(token), None, body).await
    }

    pub(crate) async fn internal(
        &self,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        send_json(&self.router, method, uri, None, Some(TEST_PROV_TOKEN), body).await
    }
}

pub(crate) fn json_request(
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov: Option<&str>,
    body: Option<Value>,
) -> Result<Request<Body>, Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    if let Some(token) = prov {
        req = req.header("x-provisioning-token", token);
    }
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    Ok(req.body(payload)?)
}

pub(crate) async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = json_request(method, uri, bearer, prov, body)?;
    let resp = app.clone().oneshot(request).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}
