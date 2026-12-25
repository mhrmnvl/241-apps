use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

use service_clients::student::StudentOptionsQuery;
pub use service_clients::student::{
    StudentClient as HttpStudentLookup, StudentOption, StudentPersonalDataParty,
    StudentPersonalDataSummary, StudentRef,
};

#[derive(Debug, Clone, Default)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentOption>, AppError>;
    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError>;
    async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError>;
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentOption>, AppError> {
        let options = StudentOptionsQuery {
            search: query.search,
            ..StudentOptionsQuery::default()
        };
        self.find_options(&options, query.limit).await
    }

    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        Self::by_ids(self, ids).await
    }

    async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError> {
        Self::personal_data_by_ids(self, ids).await
    }
}
