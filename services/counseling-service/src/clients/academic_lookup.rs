use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::academic::AcademicClient as HttpAcademicLookup;
use service_clients::academic::{ClassroomDetail, SemesterContext};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemesterRef {
    pub id: Uuid,
    pub name: String,
    pub academic_year_id: Option<Uuid>,
    pub academic_year_name: Option<String>,
    pub type_name: Option<String>,
    pub is_active: bool,
    #[schema(format = Date)]
    pub start_date: Option<String>,
    #[schema(format = Date)]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomRef {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub grade_name: Option<String>,
    pub grade_level: Option<i32>,
    pub academic_year_id: Option<Uuid>,
}

impl From<SemesterContext> for SemesterRef {
    fn from(semester: SemesterContext) -> Self {
        Self {
            id: semester.id,
            name: semester.display_name(),
            academic_year_id: Some(semester.academic_year_id),
            academic_year_name: semester.academic_year_name,
            type_name: semester.type_name,
            is_active: semester.is_active,
            start_date: semester.start_date,
            end_date: semester.end_date,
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
            grade_level: classroom.grade_level,
            academic_year_id: Some(classroom.academic_year_id),
        }
    }
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError>;
    async fn active_semester(&self) -> Result<Option<SemesterRef>, AppError>;
    async fn list_classrooms(&self) -> Result<Vec<ClassroomRef>, AppError>;
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        let rows = self.semesters().await?;
        Ok(rows.into_iter().map(SemesterRef::from).collect())
    }

    async fn active_semester(&self) -> Result<Option<SemesterRef>, AppError> {
        Ok(Self::active_semester(self).await?.map(SemesterRef::from))
    }

    async fn list_classrooms(&self) -> Result<Vec<ClassroomRef>, AppError> {
        let rows = self.classrooms(None, None).await?;
        Ok(rows.into_iter().map(ClassroomRef::from).collect())
    }
}
