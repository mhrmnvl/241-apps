mod classrooms;
mod context;
mod empty_assignments;
mod holidays;
mod public_summary;
mod teaching;
mod teaching_types;
mod types;

use service_kit::cache::TtlCache;
use service_kit::error::AppError;
use service_kit::service_client::ServiceClient;
use uuid::Uuid;

use crate::REFERENCE_TTL;
use crate::provider::Provider;

pub use context::*;
pub use empty_assignments::UnscheduledAssignment;
pub use holidays::*;
pub use public_summary::*;
pub use teaching_types::*;
pub use types::*;

const MAX_CACHED_YEARS: usize = 16;

pub struct AcademicClient {
    provider: Provider,
    active_semester: TtlCache<(), Option<SemesterContext>>,
    active_year: TtlCache<(), Option<AcademicYearSummary>>,
    year_classrooms: TtlCache<Uuid, Vec<ClassroomDetail>>,
}

impl AcademicClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
            active_semester: TtlCache::new(REFERENCE_TTL, 1),
            active_year: TtlCache::new(REFERENCE_TTL, 1),
            year_classrooms: TtlCache::new(REFERENCE_TTL, MAX_CACHED_YEARS),
        }
    }

    pub async fn active_academic_year(&self) -> Result<Option<AcademicYearSummary>, AppError> {
        self.provider.get("/academic-years/active").await
    }

    pub async fn active_academic_year_cached(
        &self,
    ) -> Result<Option<AcademicYearSummary>, AppError> {
        self.active_year
            .get_or_fetch((), self.active_academic_year())
            .await
    }

    pub async fn academic_year(&self, id: Uuid) -> Result<Option<AcademicYearSummary>, AppError> {
        self.provider
            .get(&format!("/academic-years/{id}/summary"))
            .await
    }

    pub async fn academic_years(&self) -> Result<Vec<AcademicYearSummary>, AppError> {
        self.provider.get("/academic-years/list").await
    }

    pub async fn academic_years_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<AcademicYearSummary>, AppError> {
        self.provider.by_ids("/academic-years/by-ids", ids).await
    }

    pub async fn active_semester(&self) -> Result<Option<SemesterContext>, AppError> {
        self.provider.get("/semesters/active").await
    }

    pub async fn active_semester_cached(&self) -> Result<Option<SemesterContext>, AppError> {
        self.active_semester
            .get_or_fetch((), self.active_semester())
            .await
    }

    pub async fn semester(&self, id: Uuid) -> Result<Option<SemesterContext>, AppError> {
        self.provider.get(&format!("/semesters/{id}/context")).await
    }

    pub async fn semesters(&self) -> Result<Vec<SemesterContext>, AppError> {
        self.provider.get("/semesters/list").await
    }

    pub async fn semesters_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SemesterContext>, AppError> {
        self.provider.by_ids("/semesters/by-ids", ids).await
    }

    pub async fn semesters_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<SemesterContext>, AppError> {
        let path = format!("/semesters/by-academic-year/{academic_year_id}");
        self.provider.get(&path).await
    }

    pub async fn active_grades(&self) -> Result<Vec<GradeSummary>, AppError> {
        self.provider.get("/grades/active").await
    }

    pub async fn grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError> {
        self.provider.by_ids("/grades/by-ids", ids).await
    }

    pub async fn subjects_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SubjectSummary>, AppError> {
        self.provider.by_ids("/subjects/by-ids", ids).await
    }

    pub async fn occupation(&self, id: Uuid) -> Result<Option<OptionSummary>, AppError> {
        self.provider
            .get(&format!("/occupations/{id}/summary"))
            .await
    }

    pub async fn active_options(&self, list: &str) -> Result<Vec<OptionSummary>, AppError> {
        self.provider.get(&format!("/{list}/active")).await
    }

    pub async fn options_by_ids(
        &self,
        list: &str,
        ids: &[Uuid],
    ) -> Result<Vec<OptionSummary>, AppError> {
        self.provider.by_ids(&format!("/{list}/by-ids"), ids).await
    }

    pub async fn public_summary(&self) -> Result<SchoolAcademicSnapshot, AppError> {
        self.provider.get_nested("/academic-public/summary").await
    }
}
