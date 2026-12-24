use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::student::StudentClient as HttpStudentLookup;
use service_clients::student::{StudentOption, StudentOptionsQuery};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentByUser {
    pub student_id: Uuid,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSearchRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub status: String,
    #[serde(default)]
    pub full_name: Option<String>,
}

impl From<StudentOption> for StudentSearchRef {
    fn from(student: StudentOption) -> Self {
        Self {
            id: student.id,
            user_id: student.user_id,
            nis: student.nis,
            status: student.status,
            full_name: student.name,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClassroomStudentRef {
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub nis: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<StudentByUser>, AppError>;
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError>;
    async fn list_active_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomStudentRef>, AppError>;
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<StudentByUser>, AppError> {
        let found = self.by_user(user_id).await?;
        Ok(found.student_id.map(|student_id| StudentByUser {
            student_id,
            status: found.status.unwrap_or_else(|| "ACTIVE".to_owned()),
        }))
    }

    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError> {
        let options = StudentOptionsQuery {
            search: query.search,
            ..StudentOptionsQuery::default()
        };
        let rows = self.find_options(&options, query.limit).await?;
        Ok(rows.into_iter().map(StudentSearchRef::from).collect())
    }

    async fn list_active_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomStudentRef>, AppError> {
        let rows = self
            .enrollments_of_classroom(classroom_id, Some(semester_id), None, false)
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                Some(ClassroomStudentRef {
                    student_id: row.student_id,
                    user_id: row.student_user_id?,
                    nis: row.student_nis,
                    name: row.student_name,
                })
            })
            .collect())
    }
}
