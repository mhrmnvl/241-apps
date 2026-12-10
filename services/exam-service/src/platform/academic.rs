use std::collections::HashSet;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::post_ids_chunked;

pub const CLASSROOM_BATCH_CHUNK_SIZE: usize = 500;
pub const GRADE_BATCH_CHUNK_SIZE: usize = 200;
pub const SUBJECT_BATCH_CHUNK_SIZE: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSemester {
    pub id: Uuid,
    pub academic_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TeachingPair {
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub subject_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TeachingAssignmentRef {
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomRef {
    pub id: Uuid,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradeRef {
    pub id: Uuid,
    pub level: i32,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubjectRef {
    pub id: Uuid,
    pub name: String,
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn active_semester(&self) -> Result<Option<ActiveSemester>, AppError>;
    async fn teaching_assignments_of(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentRef>, AppError>;
    async fn teaching_pairs_of(&self, employee_id: Uuid) -> Result<Vec<TeachingPair>, AppError>;
    async fn classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomRef>, AppError>;
    async fn classrooms_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomRef>, AppError>;
    async fn grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError>;
    async fn subjects_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SubjectRef>, AppError>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TeachingAssignmentDetailWire {
    subject_id: Uuid,
    subject_name: String,
    classroom_grade_id: Uuid,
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
    async fn active_semester(&self) -> Result<Option<ActiveSemester>, AppError> {
        self.client
            .get_data(&self.base_url, "/semesters/active")
            .await
    }

    async fn teaching_assignments_of(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentRef>, AppError> {
        let path = format!(
            "/teaching-assignments/by-employee?employeeId={employee_id}&semesterId={semester_id}"
        );
        self.client.get_data(&self.base_url, &path).await
    }

    async fn teaching_pairs_of(&self, employee_id: Uuid) -> Result<Vec<TeachingPair>, AppError> {
        let Some(semester) = self.active_semester().await? else {
            return Ok(Vec::new());
        };
        let path = format!(
            "/teaching-assignments/by-employee?employeeId={employee_id}&semesterId={}",
            semester.id
        );
        let rows: Vec<TeachingAssignmentDetailWire> =
            self.client.get_data(&self.base_url, &path).await?;
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for row in rows {
            if seen.insert((row.subject_id, row.classroom_grade_id)) {
                out.push(TeachingPair {
                    subject_id: row.subject_id,
                    grade_id: row.classroom_grade_id,
                    subject_name: row.subject_name,
                });
            }
        }
        Ok(out)
    }

    async fn classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomRef>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/classrooms/by-ids",
            ids,
            CLASSROOM_BATCH_CHUNK_SIZE,
        )
        .await
    }

    async fn classrooms_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomRef>, AppError> {
        let path = format!("/classrooms/by-academic-year/{academic_year_id}");
        self.client.get_data(&self.base_url, &path).await
    }

    async fn grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/grades/by-ids",
            ids,
            GRADE_BATCH_CHUNK_SIZE,
        )
        .await
    }

    async fn subjects_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SubjectRef>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/subjects/by-ids",
            ids,
            SUBJECT_BATCH_CHUNK_SIZE,
        )
        .await
    }
}
