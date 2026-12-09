use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemesterRef {
    pub id: Uuid,
    pub name: String,
    pub academic_year_id: Option<Uuid>,
    pub academic_year_name: Option<String>,
    pub type_name: Option<String>,
    pub is_active: bool,
    pub start_date: Option<String>,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemesterWire {
    id: Uuid,
    #[serde(default)]
    academic_year_id: Option<Uuid>,
    academic_year_name: Option<String>,
    type_name: Option<String>,
    is_active: bool,
    #[serde(default)]
    start_date: Option<String>,
    #[serde(default)]
    end_date: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClassroomWire {
    id: Uuid,
    code: String,
    name: Option<String>,
    grade_name: Option<String>,
    #[serde(default)]
    grade_level: Option<i32>,
    #[serde(default)]
    academic_year_id: Option<Uuid>,
}

fn format_semester_name(type_name: Option<&str>, academic_year_name: Option<&str>) -> String {
    let parts: Vec<&str> = [type_name, academic_year_name]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        "Semester".to_owned()
    } else {
        parts.join(" ")
    }
}

impl From<SemesterWire> for SemesterRef {
    fn from(wire: SemesterWire) -> Self {
        let name = format_semester_name(
            wire.type_name.as_deref(),
            wire.academic_year_name.as_deref(),
        );
        Self {
            id: wire.id,
            name,
            academic_year_id: wire.academic_year_id,
            academic_year_name: wire.academic_year_name,
            type_name: wire.type_name,
            is_active: wire.is_active,
            start_date: wire.start_date,
            end_date: wire.end_date,
        }
    }
}

impl From<ClassroomWire> for ClassroomRef {
    fn from(wire: ClassroomWire) -> Self {
        let name = wire
            .name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map_or_else(|| wire.code.clone(), str::to_owned);
        Self {
            id: wire.id,
            code: wire.code,
            name,
            grade_name: wire.grade_name,
            grade_level: wire.grade_level,
            academic_year_id: wire.academic_year_id,
        }
    }
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError>;
    async fn active_semester(&self) -> Result<Option<SemesterRef>, AppError>;
    async fn list_classrooms(&self) -> Result<Vec<ClassroomRef>, AppError>;
}

pub struct HttpAcademicLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        let rows: Vec<SemesterWire> = self
            .client
            .get_data(&self.base_url, "/semesters/list")
            .await?;
        Ok(rows.into_iter().map(SemesterRef::from).collect())
    }

    async fn active_semester(&self) -> Result<Option<SemesterRef>, AppError> {
        let active: Option<SemesterWire> = self
            .client
            .get_data(&self.base_url, "/semesters/active")
            .await?;
        Ok(active.map(SemesterRef::from))
    }

    async fn list_classrooms(&self) -> Result<Vec<ClassroomRef>, AppError> {
        let rows: Vec<ClassroomWire> = self
            .client
            .get_data(&self.base_url, "/classrooms/list")
            .await?;
        Ok(rows.into_iter().map(ClassroomRef::from).collect())
    }
}
