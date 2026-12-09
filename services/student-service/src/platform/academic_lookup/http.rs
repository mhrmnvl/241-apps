use std::fmt::Write as _;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use super::{
    AcademicLookupPort, AcademicYearSummary, ClassroomContext, ClassroomDetail, ClassroomSummary,
    EducationSummary, GradeLevelRef, GradeSummary, OccupationSummary, SemesterContext,
};

#[derive(Serialize)]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

struct Nullable<T>(Option<T>);

impl<'de, T: DeserializeOwned> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        if value.is_null() {
            Ok(Self(None))
        } else {
            serde_json::from_value(value)
                .map(|item| Self(Some(item)))
                .map_err(serde::de::Error::custom)
        }
    }
}

pub struct HttpAcademicLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, AppError> {
        self.client.get_data(&self.base_url, path).await
    }

    async fn get_nullable<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, AppError> {
        let parsed: Nullable<T> = self.get(path).await?;
        Ok(parsed.0)
    }

    async fn post_ids<T: DeserializeOwned>(
        &self,
        path: &str,
        ids: &[Uuid],
    ) -> Result<Vec<T>, AppError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.client
            .post_data(&self.base_url, path, &IdsRequest { ids })
            .await
    }
}

fn encode_path_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn classroom_context_path(
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    subject_limit: Option<u32>,
) -> String {
    let mut params = Vec::new();
    if let Some(sem) = semester_id {
        params.push(format!("semesterId={sem}"));
    }
    if let Some(limit) = subject_limit {
        params.push(format!("subjectLimit={limit}"));
    }
    if params.is_empty() {
        format!("/classrooms/{classroom_id}/context")
    } else {
        format!("/classrooms/{classroom_id}/context?{}", params.join("&"))
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn find_active_academic_year(&self) -> Result<Option<AcademicYearSummary>, AppError> {
        self.get_nullable("/academic-years/active").await
    }

    async fn find_academic_year(&self, id: Uuid) -> Result<Option<AcademicYearSummary>, AppError> {
        self.get_nullable(&format!("/academic-years/{id}/summary"))
            .await
    }

    async fn list_academic_years(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<AcademicYearSummary>, AppError> {
        self.post_ids("/academic-years/by-ids", ids).await
    }

    async fn find_active_semester(&self) -> Result<Option<SemesterContext>, AppError> {
        self.get_nullable("/semesters/active").await
    }

    async fn find_semester_context(&self, id: Uuid) -> Result<Option<SemesterContext>, AppError> {
        self.get_nullable(&format!("/semesters/{id}/context")).await
    }

    async fn list_semesters_by_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<SemesterContext>, AppError> {
        self.get(&format!("/semesters/by-academic-year/{academic_year_id}"))
            .await
    }

    async fn list_semesters_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SemesterContext>, AppError> {
        self.post_ids("/semesters/by-ids", ids).await
    }

    async fn find_classroom_detail(&self, id: Uuid) -> Result<Option<ClassroomDetail>, AppError> {
        self.get_nullable(&format!("/classrooms/{id}/detail")).await
    }

    async fn list_classrooms_by_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        self.get(&format!("/classrooms/by-academic-year/{academic_year_id}"))
            .await
    }

    async fn list_classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError> {
        self.post_ids("/classrooms/by-ids", ids).await
    }

    async fn find_classroom(&self, id: Uuid) -> Result<Option<ClassroomSummary>, AppError> {
        self.get_nullable(&format!("/classrooms/{id}/summary"))
            .await
    }

    async fn find_classroom_by_code(
        &self,
        code: &str,
    ) -> Result<Option<ClassroomSummary>, AppError> {
        let trimmed = code.trim();
        if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
            return Ok(None);
        }
        let encoded = encode_path_segment(trimmed);
        self.get_nullable(&format!("/classrooms/by-code/{encoded}"))
            .await
    }

    async fn list_classroom_codes(&self) -> Result<Vec<String>, AppError> {
        self.get("/classrooms/codes").await
    }

    async fn list_grade_levels_for_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<GradeLevelRef>, AppError> {
        self.get(&format!(
            "/classrooms/grade-levels?academicYearId={academic_year_id}"
        ))
        .await
    }

    async fn find_classroom_context(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        subject_limit: Option<u32>,
    ) -> Result<Option<ClassroomContext>, AppError> {
        let path = classroom_context_path(classroom_id, semester_id, subject_limit);
        self.get_nullable(&path).await
    }

    async fn list_grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError> {
        self.post_ids("/grades/by-ids", ids).await
    }

    async fn list_grade_levels(&self) -> Result<Vec<i32>, AppError> {
        self.get("/grades/levels").await
    }

    async fn find_grade_by_level(&self, level: i32) -> Result<Option<GradeSummary>, AppError> {
        self.get_nullable(&format!("/grades/by-level/{level}"))
            .await
    }

    async fn find_occupation(&self, id: Uuid) -> Result<Option<OccupationSummary>, AppError> {
        self.get_nullable(&format!("/occupations/{id}/summary"))
            .await
    }

    async fn list_occupations_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<OccupationSummary>, AppError> {
        self.post_ids("/occupations/by-ids", ids).await
    }

    async fn list_educations_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<EducationSummary>, AppError> {
        self.post_ids("/educations/by-ids", ids).await
    }
}
