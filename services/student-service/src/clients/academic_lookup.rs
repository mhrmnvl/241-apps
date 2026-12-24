use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

pub use service_clients::academic::AcademicClient as HttpAcademicLookup;
pub use service_clients::academic::*;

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
    async fn list_active_classrooms(&self) -> Result<Vec<ClassroomDetail>, AppError>;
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
    async fn list_active_grades(&self) -> Result<Vec<GradeSummary>, AppError>;
    async fn find_occupation(&self, id: Uuid) -> Result<Option<OptionSummary>, AppError>;
    async fn list_occupations_by_ids(&self, ids: &[Uuid]) -> Result<Vec<OptionSummary>, AppError>;
    async fn list_educations_by_ids(&self, ids: &[Uuid]) -> Result<Vec<OptionSummary>, AppError>;
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn find_active_academic_year(&self) -> Result<Option<AcademicYearSummary>, AppError> {
        self.active_academic_year().await
    }

    async fn find_academic_year(&self, id: Uuid) -> Result<Option<AcademicYearSummary>, AppError> {
        self.academic_year(id).await
    }

    async fn list_academic_years(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<AcademicYearSummary>, AppError> {
        self.academic_years_by_ids(ids).await
    }

    async fn find_active_semester(&self) -> Result<Option<SemesterContext>, AppError> {
        self.active_semester().await
    }

    async fn find_semester_context(&self, id: Uuid) -> Result<Option<SemesterContext>, AppError> {
        self.semester(id).await
    }

    async fn list_semesters_by_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<SemesterContext>, AppError> {
        self.semesters_of_year(academic_year_id).await
    }

    async fn list_semesters_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SemesterContext>, AppError> {
        self.semesters_by_ids(ids).await
    }

    async fn find_classroom_detail(&self, id: Uuid) -> Result<Option<ClassroomDetail>, AppError> {
        self.classroom(id).await
    }

    async fn list_classrooms_by_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        self.classrooms_of_year(academic_year_id).await
    }

    async fn list_classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError> {
        self.classrooms_by_ids(ids).await
    }

    async fn list_active_classrooms(&self) -> Result<Vec<ClassroomDetail>, AppError> {
        self.classrooms(None, None).await
    }

    async fn list_grade_levels_for_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<GradeLevelRef>, AppError> {
        self.grade_levels_of_year(academic_year_id).await
    }

    async fn find_classroom_context(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        subject_limit: Option<u32>,
    ) -> Result<Option<ClassroomContext>, AppError> {
        self.classroom_context(classroom_id, semester_id, subject_limit)
            .await
    }

    async fn list_grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError> {
        self.grades_by_ids(ids).await
    }

    async fn list_active_grades(&self) -> Result<Vec<GradeSummary>, AppError> {
        self.active_grades().await
    }

    async fn find_occupation(&self, id: Uuid) -> Result<Option<OptionSummary>, AppError> {
        self.occupation(id).await
    }

    async fn list_occupations_by_ids(&self, ids: &[Uuid]) -> Result<Vec<OptionSummary>, AppError> {
        self.options_by_ids("occupations", ids).await
    }

    async fn list_educations_by_ids(&self, ids: &[Uuid]) -> Result<Vec<OptionSummary>, AppError> {
        self.options_by_ids("educations", ids).await
    }
}
