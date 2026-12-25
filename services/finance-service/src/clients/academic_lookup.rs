use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::academic::AcademicClient as HttpAcademicLookup;
use service_clients::academic::{
    AcademicYearSummary, ClassroomDetail, GradeSummary, SemesterContext,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AcademicYearRef {
    pub id: Uuid,
    pub name: String,
}

impl From<AcademicYearSummary> for AcademicYearRef {
    fn from(year: AcademicYearSummary) -> Self {
        Self {
            id: year.id,
            name: year.name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SemesterRef {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub academic_year_name: Option<String>,
    #[serde(default)]
    pub type_id: Option<Uuid>,
    #[serde(default)]
    pub type_name: Option<String>,
    pub is_active: bool,
    #[serde(default)]
    #[schema(format = Date)]
    pub start_date: Option<String>,
    #[serde(default)]
    #[schema(format = Date)]
    pub end_date: Option<String>,
    pub sequence: i32,
}

impl From<SemesterContext> for SemesterRef {
    fn from(semester: SemesterContext) -> Self {
        Self {
            id: semester.id,
            academic_year_id: semester.academic_year_id,
            academic_year_name: semester.academic_year_name,
            type_id: semester.type_id,
            type_name: semester.type_name,
            is_active: semester.is_active,
            start_date: semester.start_date,
            end_date: semester.end_date,
            sequence: semester.sequence,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradeRef {
    pub id: Uuid,
    pub level: i32,
    #[serde(default)]
    pub name: Option<String>,
}

impl From<GradeSummary> for GradeRef {
    fn from(grade: GradeSummary) -> Self {
        Self {
            id: grade.id,
            level: grade.level,
            name: grade.name,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct ClassroomListQuery {
    pub academic_year_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomRef {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    #[serde(default)]
    pub grade_level: Option<i32>,
    #[serde(default)]
    pub grade_name: Option<String>,
}

impl From<ClassroomDetail> for ClassroomRef {
    fn from(classroom: ClassroomDetail) -> Self {
        Self {
            id: classroom.id,
            code: classroom.code,
            name: classroom.name,
            grade_id: classroom.grade_id,
            academic_year_id: classroom.academic_year_id,
            capacity: classroom.capacity,
            grade_level: classroom.grade_level,
            grade_name: classroom.grade_name,
        }
    }
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError>;
    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError>;
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError>;
    async fn list_grades(&self) -> Result<Vec<GradeRef>, AppError>;
    async fn list_classrooms(
        &self,
        query: &ClassroomListQuery,
    ) -> Result<Vec<ClassroomRef>, AppError>;
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        let year = Self::active_academic_year(self).await?;
        Ok(year.map(AcademicYearRef::from))
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        let rows = self.academic_years().await?;
        Ok(rows.into_iter().map(AcademicYearRef::from).collect())
    }

    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        let rows = self.semesters().await?;
        Ok(rows.into_iter().map(SemesterRef::from).collect())
    }

    async fn list_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        let rows = self.active_grades().await?;
        Ok(rows.into_iter().map(GradeRef::from).collect())
    }

    async fn list_classrooms(
        &self,
        query: &ClassroomListQuery,
    ) -> Result<Vec<ClassroomRef>, AppError> {
        let rows = self
            .classrooms(query.academic_year_id, query.grade_id)
            .await?;
        Ok(rows.into_iter().map(ClassroomRef::from).collect())
    }
}
