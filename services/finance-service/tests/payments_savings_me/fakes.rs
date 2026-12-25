#![allow(dead_code, reason = "shared helpers for payment tests")]

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use finance_service::platform::academic_lookup::{
    AcademicLookupPort, AcademicYearRef, ClassroomListQuery, ClassroomRef, GradeRef, SemesterRef,
};
use finance_service::platform::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use finance_service::platform::student_lookup::{
    EnrollmentSearchQuery, StudentEnrollmentRef, StudentLookupPort, StudentLookupRef, StudentRef,
    StudentSearchQuery,
};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub struct MapIdentity {
    pub tokens: HashMap<String, Identity>,
}

impl MapIdentity {
    pub fn with_entries(entries: Vec<(String, Identity)>) -> Self {
        Self {
            tokens: entries.into_iter().collect(),
        }
    }
}

pub fn assert_voided_by(record: &Value, actor: Uuid) {
    assert_eq!(record["voidedById"], actor.to_string());
    assert_eq!(record["voidedByName"], staff_name(actor));
    assert!(record["voidedAt"].is_string());
}

pub fn staff_name(user_id: Uuid) -> String {
    format!("Staff {user_id}")
}

#[async_trait]
impl IdentityPort for MapIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(self.tokens.get(access_token).cloned())
    }

    async fn names(&self, user_ids: &[Uuid]) -> HashMap<Uuid, String> {
        user_ids.iter().map(|id| (*id, staff_name(*id))).collect()
    }
}

#[derive(Default)]
pub struct RecordingAudit {
    pub entries: Mutex<Vec<AuditLogEntry>>,
}

impl RecordingAudit {
    pub fn snapshot(&self) -> Result<Vec<AuditLogEntry>, Box<dyn std::error::Error>> {
        let guard = self.entries.lock().map_err(|_| "audit mutex poisoned")?;
        Ok(guard.clone())
    }
}

#[async_trait]
impl AuditLogClient for RecordingAudit {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| AppError::internal("audit mutex poisoned"))?;
        guard.push(entry);
        Ok(())
    }
}

#[derive(Default)]
pub struct MemoryStorage {
    pub objects: Mutex<HashMap<String, StoredObject>>,
    pub deleted_keys: Mutex<Vec<String>>,
    pub on_put_void_payment: Mutex<Option<(PgPool, Uuid)>>,
}

impl MemoryStorage {
    pub fn keys(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let guard = self.objects.lock().map_err(|_| "storage mutex poisoned")?;
        Ok(guard.keys().cloned().collect())
    }

    pub fn deleted(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let guard = self
            .deleted_keys
            .lock()
            .map_err(|_| "deleted mutex poisoned")?;
        Ok(guard.clone())
    }

    pub fn arm_void_on_next_put(
        &self,
        pool: PgPool,
        payment_id: Uuid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = self
            .on_put_void_payment
            .lock()
            .map_err(|_| "hook mutex poisoned")?;
        *guard = Some((pool, payment_id));
        Ok(())
    }
}

#[async_trait]
impl ObjectStoragePort for MemoryStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        {
            let mut guard = self
                .objects
                .lock()
                .map_err(|_| AppError::internal("storage mutex poisoned"))?;
            guard.insert(
                key.to_owned(),
                StoredObject {
                    bytes,
                    content_type: content_type.to_owned(),
                },
            );
        }
        let maybe_hook = {
            let mut guard = self
                .on_put_void_payment
                .lock()
                .map_err(|_| AppError::internal("hook mutex poisoned"))?;
            guard.take()
        };
        if let Some((pool, payment_id)) = maybe_hook {
            sqlx::query(
                "UPDATE student_payments SET status = 'VOIDED', void_reason = 'race' WHERE id = $1",
            )
            .bind(payment_id)
            .execute(&pool)
            .await?;
        }
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        let guard = self
            .objects
            .lock()
            .map_err(|_| AppError::internal("storage mutex poisoned"))?;
        guard
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        {
            let mut guard = self
                .objects
                .lock()
                .map_err(|_| AppError::internal("storage mutex poisoned"))?;
            guard.remove(key);
        }
        let mut deleted = self
            .deleted_keys
            .lock()
            .map_err(|_| AppError::internal("deleted mutex poisoned"))?;
        deleted.push(key.to_owned());
        Ok(())
    }
}

pub struct StubAcademicLookup;

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        Ok(None)
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_classrooms(
        &self,
        _query: &ClassroomListQuery,
    ) -> Result<Vec<ClassroomRef>, AppError> {
        Ok(Vec::new())
    }
}

pub enum FakeSchoolProfileMode {
    Some(SchoolProfileRef),
    Failing,
}

pub struct FakeIdentityLookup {
    pub mode: FakeSchoolProfileMode,
}

#[async_trait]
impl IdentityLookupPort for FakeIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        match &self.mode {
            FakeSchoolProfileMode::Some(profile) => Ok(Some(profile.clone())),
            FakeSchoolProfileMode::Failing => {
                Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
            }
        }
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        Ok(HashMap::new())
    }
}

pub struct FakeStudentLookup {
    pub students: Vec<StudentLookupRef>,
    pub fail_reads: bool,
}

#[async_trait]
impl StudentLookupPort for FakeStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        if self.fail_reads {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let needle = query.search.as_deref().map(str::to_ascii_lowercase);
        Ok(self
            .students
            .iter()
            .filter(|s| query.grade_id.is_none_or(|g| s.grade_id == Some(g)))
            .filter(|s| {
                needle.as_ref().is_none_or(|n| {
                    s.nis.to_ascii_lowercase().contains(n)
                        || s.full_name
                            .as_deref()
                            .unwrap_or("")
                            .to_ascii_lowercase()
                            .contains(n)
                })
            })
            .cloned()
            .collect())
    }

    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        if self.fail_reads {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .students
            .iter()
            .find(|s| s.user_id == user_id)
            .map(|s| s.id))
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        if self.fail_reads {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .students
            .iter()
            .filter(|s| ids.contains(&s.id))
            .map(|s| StudentRef {
                id: s.id,
                user_id: s.user_id,
                nis: s.nis.clone(),
                full_name: s.full_name.clone(),
            })
            .collect())
    }

    async fn search_enrollments(
        &self,
        _query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError> {
        Ok(Vec::new())
    }
}
