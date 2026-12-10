use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::build_path_with_query;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AcademicYearRef {
    pub id: Uuid,
    pub name: String,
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
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    pub sequence: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradeRef {
    pub id: Uuid,
    pub level: i32,
    #[serde(default)]
    pub name: Option<String>,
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

pub struct HttpAcademicLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/academic-years/active")
            .await
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/academic-years/list")
            .await
    }

    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/semesters/list")
            .await
    }

    async fn list_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        self.client.get_data(&self.base_url, "/grades/active").await
    }

    async fn list_classrooms(
        &self,
        query: &ClassroomListQuery,
    ) -> Result<Vec<ClassroomRef>, AppError> {
        let mut params = Vec::new();
        if let Some(ay_id) = query.academic_year_id {
            params.push(("academicYearId", ay_id.to_string()));
        }
        if let Some(grade_id) = query.grade_id {
            params.push(("gradeId", grade_id.to_string()));
        }
        let path = build_path_with_query("/classrooms/list", &params);
        self.client.get_data(&self.base_url, &path).await
    }
}
