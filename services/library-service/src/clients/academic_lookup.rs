use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::academic::AcademicClient as HttpAcademicLookup;
use service_clients::academic::{ClassroomDetail, SemesterContext};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SemesterRef {
    pub id: Uuid,
    pub name: String,
    pub academic_year_name: Option<String>,
    pub type_name: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomRef {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub grade_name: Option<String>,
}

impl From<SemesterContext> for SemesterRef {
    fn from(semester: SemesterContext) -> Self {
        Self {
            id: semester.id,
            name: semester.display_name(),
            academic_year_name: semester.academic_year_name,
            type_name: semester.type_name,
            is_active: semester.is_active,
        }
    }
}

impl From<ClassroomDetail> for ClassroomRef {
    fn from(classroom: ClassroomDetail) -> Self {
        Self {
            id: classroom.id,
            name: classroom.display_name(),
            code: classroom.code,
            grade_name: classroom.grade_name,
        }
    }
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError>;
    async fn active_semester_id(&self) -> Result<Option<Uuid>, AppError>;
    async fn list_classrooms(&self) -> Result<Vec<ClassroomRef>, AppError>;
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        let rows = self.semesters().await?;
        Ok(rows.into_iter().map(SemesterRef::from).collect())
    }

    async fn active_semester_id(&self) -> Result<Option<Uuid>, AppError> {
        Ok(self.active_semester().await?.map(|semester| semester.id))
    }

    async fn list_classrooms(&self) -> Result<Vec<ClassroomRef>, AppError> {
        let rows = self.classrooms(None, None).await?;
        Ok(rows.into_iter().map(ClassroomRef::from).collect())
    }
}
