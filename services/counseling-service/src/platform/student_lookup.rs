use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::student::StudentClient as HttpStudentLookup;
use service_clients::student::{
    StudentDirectoryRow, StudentOption, StudentOptionsQuery, StudentPersonalDataParty,
    StudentPersonalDataSummary, StudentRef,
};

#[derive(Debug, Clone, Default)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentSearchRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: Option<String>,
    pub status: String,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub full_name: Option<String>,
}

impl From<StudentOption> for StudentSearchRef {
    fn from(student: StudentOption) -> Self {
        Self {
            id: student.id,
            user_id: student.user_id,
            nis: student.nis,
            nisn: student.nisn,
            status: student.status,
            grade_id: student.grade_id,
            grade_name: student.grade_name,
            full_name: student.name,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentDirectoryRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: String,
    #[serde(default)]
    pub active_classroom_id: Option<Uuid>,
}

impl From<StudentDirectoryRow> for StudentDirectoryRef {
    fn from(student: StudentDirectoryRow) -> Self {
        Self {
            id: student.id,
            user_id: student.user_id,
            nis: student.nis,
            nisn: student.nisn,
            active_classroom_id: student.active_classroom_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentBasicRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
}

impl From<StudentRef> for StudentBasicRef {
    fn from(student: StudentRef) -> Self {
        Self {
            id: student.id,
            user_id: student.user_id,
            nis: student.nis,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataPartyRef {
    pub name: String,
    #[serde(default)]
    pub occupation: Option<String>,
}

impl From<StudentPersonalDataParty> for StudentPersonalDataPartyRef {
    fn from(party: StudentPersonalDataParty) -> Self {
        Self {
            name: party.name,
            occupation: party.occupation,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub father: Option<StudentPersonalDataPartyRef>,
    #[serde(default)]
    pub mother: Option<StudentPersonalDataPartyRef>,
    #[serde(default)]
    pub guardian: Option<StudentPersonalDataPartyRef>,
}

impl From<StudentPersonalDataSummary> for StudentPersonalDataRef {
    fn from(student: StudentPersonalDataSummary) -> Self {
        Self {
            id: student.id,
            user_id: student.user_id,
            father: student.father.map(Into::into),
            mother: student.mother.map(Into::into),
            guardian: student.guardian.map(Into::into),
        }
    }
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError>;
    async fn list_active_directory(&self) -> Result<Vec<StudentDirectoryRef>, AppError>;
    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentBasicRef>, AppError>;
    async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataRef>, AppError>;
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError> {
        let options = StudentOptionsQuery {
            search: query.search,
            ..StudentOptionsQuery::default()
        };
        let rows = self.find_options(&options, query.limit).await?;
        Ok(rows.into_iter().map(StudentSearchRef::from).collect())
    }

    async fn list_active_directory(&self) -> Result<Vec<StudentDirectoryRef>, AppError> {
        let rows = self.active_directory().await?;
        Ok(rows.into_iter().map(StudentDirectoryRef::from).collect())
    }

    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentBasicRef>, AppError> {
        let rows = Self::by_ids(self, ids).await?;
        Ok(rows.into_iter().map(StudentBasicRef::from).collect())
    }

    async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataRef>, AppError> {
        let rows = Self::personal_data_by_ids(self, ids).await?;
        Ok(rows.into_iter().map(StudentPersonalDataRef::from).collect())
    }
}
