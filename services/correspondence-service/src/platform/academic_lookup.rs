use std::time::Duration;

use async_trait::async_trait;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::ttl_cache::TtlCache;
use crate::platform::{LookupOutcome, normalize_optional_url};

const ACTIVE_YEAR_CACHE_KEY: &str = "default";
const MAX_CACHE_ENTRIES: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveAcademicYearRef {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomRef {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub grade_level: Option<i32>,
    #[serde(default)]
    pub grade_name: Option<String>,
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<ActiveAcademicYearRef>>;
    async fn list_classrooms(&self, academic_year_id: Uuid) -> LookupOutcome<Vec<ClassroomRef>>;
}

pub struct HttpAcademicLookup {
    client: ServiceClient,
    base_url: Option<String>,
    active_year_cache: TtlCache<&'static str, Option<ActiveAcademicYearRef>>,
    classrooms_cache: TtlCache<Uuid, Vec<ClassroomRef>>,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            client,
            base_url: normalize_optional_url(base_url),
            active_year_cache: TtlCache::new(ttl, MAX_CACHE_ENTRIES),
            classrooms_cache: TtlCache::new(ttl, MAX_CACHE_ENTRIES),
        }
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<ActiveAcademicYearRef>> {
        if let Some(cached) = self.active_year_cache.get(&ACTIVE_YEAR_CACHE_KEY).await {
            return LookupOutcome::ok(cached);
        }
        let Some(base_url) = self.base_url.as_deref() else {
            tracing::warn!(
                "ACADEMIC_SERVICE_URL is not configured; degrading active academic year lookup"
            );
            return LookupOutcome::degraded(None);
        };
        match self
            .client
            .get_data::<Option<ActiveAcademicYearRef>>(base_url, "/academic-years/active")
            .await
        {
            Ok(active_year) => {
                self.active_year_cache
                    .insert(ACTIVE_YEAR_CACHE_KEY, active_year.clone())
                    .await;
                LookupOutcome::ok(active_year)
            }
            Err(err) => {
                tracing::warn!(error = %err, "academic active year lookup failed; degrading");
                LookupOutcome::degraded(None)
            }
        }
    }

    async fn list_classrooms(&self, academic_year_id: Uuid) -> LookupOutcome<Vec<ClassroomRef>> {
        if let Some(cached) = self.classrooms_cache.get(&academic_year_id).await {
            return LookupOutcome::ok(cached);
        }
        let Some(base_url) = self.base_url.as_deref() else {
            tracing::warn!(
                %academic_year_id,
                "ACADEMIC_SERVICE_URL is not configured; degrading classrooms lookup"
            );
            return LookupOutcome::degraded(Vec::new());
        };
        let path = format!("/classrooms/by-academic-year/{academic_year_id}");
        match self
            .client
            .get_data::<Vec<ClassroomRef>>(base_url, &path)
            .await
        {
            Ok(rows) => {
                self.classrooms_cache
                    .insert(academic_year_id, rows.clone())
                    .await;
                LookupOutcome::ok(rows)
            }
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    %academic_year_id,
                    "academic classrooms lookup failed; degrading"
                );
                LookupOutcome::degraded(Vec::new())
            }
        }
    }
}
