use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::service_client::ServiceClient;
use service_clients::academic::AcademicClient;
pub use service_clients::academic::{AcademicYearSummary, ClassroomDetail};
use uuid::Uuid;

use crate::platform::{LookupOutcome, answer_or_default, normalize_optional_url};

const MAX_CACHE_ENTRIES: usize = 16;

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<AcademicYearSummary>>;
    async fn list_classrooms(&self, academic_year_id: Uuid) -> LookupOutcome<Vec<ClassroomDetail>>;
}

pub struct HttpAcademicLookup {
    academic: Option<AcademicClient>,
    active_year: TtlCache<(), Option<AcademicYearSummary>>,
    classrooms: TtlCache<Uuid, Vec<ClassroomDetail>>,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            academic: normalize_optional_url(base_url).map(|url| AcademicClient::new(client, url)),
            active_year: TtlCache::new(ttl, 1),
            classrooms: TtlCache::new(ttl, MAX_CACHE_ENTRIES),
        }
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<AcademicYearSummary>> {
        let answer = self.academic.as_ref().map(|academic| {
            self.active_year
                .get_or_fetch((), academic.active_academic_year())
        });
        answer_or_default("academic", answer).await
    }

    async fn list_classrooms(&self, academic_year_id: Uuid) -> LookupOutcome<Vec<ClassroomDetail>> {
        let answer = self.academic.as_ref().map(|academic| {
            self.classrooms.get_or_fetch(
                academic_year_id,
                academic.classrooms_of_year(academic_year_id),
            )
        });
        answer_or_default("academic", answer).await
    }
}
