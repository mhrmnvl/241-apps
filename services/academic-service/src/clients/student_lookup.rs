use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::student::{
    RolloverCounts, StudentClient as HttpStudentLookup, StudentRef,
};
use uuid::Uuid;

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn list_students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError>;
    async fn find_active_classroom_id(&self, student_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn count_enrollments_by_classroom(&self, classroom_id: Uuid) -> Result<i64, AppError>;
    async fn count_enrollments_by_semester(&self, semester_id: Uuid) -> Result<i64, AppError>;
    async fn count_enrollments_by_semesters(
        &self,
        semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError>;
    async fn rollover_enrollments(
        &self,
        source_semester_id: Uuid,
        target_semester_id: Uuid,
        classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError>;
    async fn count_parents_by_occupation(&self, occupation_id: Uuid) -> Result<i64, AppError>;
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        Ok(self.by_user(user_id).await?.student_id)
    }

    async fn list_students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        self.by_ids(ids).await
    }

    async fn find_active_classroom_id(&self, student_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let enrollment = self.active_enrollment(student_id, None).await?;
        Ok(enrollment.map(|enrollment| enrollment.classroom_id))
    }

    async fn count_enrollments_by_classroom(&self, classroom_id: Uuid) -> Result<i64, AppError> {
        self.count_by_classroom(classroom_id).await
    }

    async fn count_enrollments_by_semester(&self, semester_id: Uuid) -> Result<i64, AppError> {
        self.count_by_semester(semester_id).await
    }

    async fn count_enrollments_by_semesters(
        &self,
        semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError> {
        self.count_by_semesters(semester_ids).await
    }

    async fn rollover_enrollments(
        &self,
        source_semester_id: Uuid,
        target_semester_id: Uuid,
        classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError> {
        self.rollover(source_semester_id, target_semester_id, classroom_id_map)
            .await
    }

    async fn count_parents_by_occupation(&self, occupation_id: Uuid) -> Result<i64, AppError> {
        Self::count_parents_by_occupation(self, occupation_id).await
    }
}
