use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::student::{
    EnrollmentSummary, IssueParticipantNumbersResult, StudentClient as HttpStudentLookup,
    StudentRef,
};
use uuid::Uuid;

const MAX_CLASSROOM_STUDENTS: i64 = 500;

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError>;
    async fn find_active_enrollment(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError>;
    async fn list_active_enrollments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn find_participant_number(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<String>, AppError>;
    async fn lookup_participant_numbers(
        &self,
        student_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<HashMap<Uuid, String>, AppError>;
    async fn issue_participant_numbers(
        &self,
        semester_id: Uuid,
    ) -> Result<IssueParticipantNumbersResult, AppError>;
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        Ok(self.by_user(user_id).await?.student_id)
    }

    async fn students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        self.by_ids(ids).await
    }

    async fn find_active_enrollment(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError> {
        self.active_enrollment(student_id, semester_id).await
    }

    async fn list_active_enrollments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.enrollments_of_classroom(
            classroom_id,
            Some(semester_id),
            Some(MAX_CLASSROOM_STUDENTS),
            false,
        )
        .await
    }

    async fn find_participant_number(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        self.participant_number(student_id, semester_id).await
    }

    async fn lookup_participant_numbers(
        &self,
        student_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<HashMap<Uuid, String>, AppError> {
        self.participant_numbers(student_ids, semester_id).await
    }

    async fn issue_participant_numbers(
        &self,
        semester_id: Uuid,
    ) -> Result<IssueParticipantNumbersResult, AppError> {
        Self::issue_participant_numbers(self, semester_id).await
    }
}
