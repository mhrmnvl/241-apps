use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

pub use service_clients::student::{
    ClassroomEnrollmentCount, EnrollmentSearchQuery, EnrollmentSummary,
    StudentClient as HttpEnrollmentLookup,
};

#[async_trait]
pub trait EnrollmentLookupPort: Send + Sync {
    async fn find_summary(&self, id: Uuid) -> Result<Option<EnrollmentSummary>, AppError>;
    async fn find_active_by_student(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError>;
    async fn search(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn count_by_classrooms(
        &self,
        classroom_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomEnrollmentCount>, AppError>;
    async fn list_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        limit: Option<i64>,
    ) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn count_active(&self, ids: &[Uuid]) -> Result<i64, AppError>;
}

#[async_trait]
impl EnrollmentLookupPort for HttpEnrollmentLookup {
    async fn find_summary(&self, id: Uuid) -> Result<Option<EnrollmentSummary>, AppError> {
        self.enrollment(id).await
    }

    async fn find_active_by_student(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError> {
        self.active_enrollment(student_id, semester_id).await
    }

    async fn search(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.search_enrollments(query).await
    }

    async fn count_by_classrooms(
        &self,
        classroom_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomEnrollmentCount>, AppError> {
        Self::count_by_classrooms(self, classroom_ids, semester_id).await
    }

    async fn list_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        limit: Option<i64>,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.enrollments_of_classroom(classroom_id, semester_id, limit, true)
            .await
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.enrollments_by_ids(ids).await
    }

    async fn count_active(&self, ids: &[Uuid]) -> Result<i64, AppError> {
        Self::count_active(self, ids).await
    }
}
