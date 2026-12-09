mod http;

use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

pub use crate::platform::academic_types::*;
pub use http::HttpAcademicLookup;

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn find_active_academic_year(&self) -> Result<Option<AcademicYearSummary>, AppError>;
    async fn find_academic_year(&self, id: Uuid) -> Result<Option<AcademicYearSummary>, AppError>;
    async fn list_academic_years(&self, ids: &[Uuid])
    -> Result<Vec<AcademicYearSummary>, AppError>;
    async fn find_active_semester(&self) -> Result<Option<SemesterContext>, AppError>;
    async fn find_semester_context(&self, id: Uuid) -> Result<Option<SemesterContext>, AppError>;
    async fn list_semesters_by_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<SemesterContext>, AppError>;
    async fn list_semesters_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SemesterContext>, AppError>;
    async fn find_classroom_detail(&self, id: Uuid) -> Result<Option<ClassroomDetail>, AppError>;
    async fn list_classrooms_by_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError>;
    async fn list_classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError>;
    async fn find_classroom(&self, id: Uuid) -> Result<Option<ClassroomSummary>, AppError>;
    async fn find_classroom_by_code(
        &self,
        code: &str,
    ) -> Result<Option<ClassroomSummary>, AppError>;
    async fn list_classroom_codes(&self) -> Result<Vec<String>, AppError>;
    async fn list_grade_levels_for_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<GradeLevelRef>, AppError>;
    async fn find_classroom_context(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        subject_limit: Option<u32>,
    ) -> Result<Option<ClassroomContext>, AppError>;
    async fn list_grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError>;
    async fn list_grade_levels(&self) -> Result<Vec<i32>, AppError>;
    async fn find_grade_by_level(&self, level: i32) -> Result<Option<GradeSummary>, AppError>;
    async fn find_occupation(&self, id: Uuid) -> Result<Option<OccupationSummary>, AppError>;
    async fn list_occupations_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<OccupationSummary>, AppError>;
    async fn list_educations_by_ids(&self, ids: &[Uuid])
    -> Result<Vec<EducationSummary>, AppError>;
}
