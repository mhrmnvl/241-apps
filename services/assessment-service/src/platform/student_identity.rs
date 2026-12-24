use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

pub use service_clients::student::{
    ParentContactDto, StudentClient as HttpStudentIdentity, StudentPersonalDataParty,
    StudentPersonalDataSummary,
};

#[async_trait]
pub trait StudentIdentityPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn find_personal_data(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError>;
}

#[async_trait]
impl StudentIdentityPort for HttpStudentIdentity {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        Ok(self.by_user(user_id).await?.student_id)
    }

    async fn find_personal_data(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError> {
        self.personal_data_by_ids(ids).await
    }
}
