use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::http_helpers::post_ids_chunked;

const CLASSROOM_COUNT_BATCH_LIMIT: usize = 500;
const ENROLLMENT_IDS_BATCH_LIMIT: usize = 1_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSummary {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub status: Option<String>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    pub student_gender: Option<String>,
    pub student_name: Option<String>,
    pub student_birth_place: Option<String>,
    pub student_birth_date: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classroom_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semester_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomEnrollmentCount {
    pub classroom_id: Uuid,
    pub count: i64,
}

#[async_trait]
pub trait EnrollmentLookupPort: Send + Sync {
    async fn find_summary(&self, id: Uuid) -> Result<Option<EnrollmentSummary>, AppError>;
    async fn find_active_by_student(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError>;
    async fn search(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn count_by_classrooms(
        &self,
        classroom_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomEnrollmentCount>, AppError>;
    async fn list_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        limit: Option<i64>,
    ) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EnrollmentSummary>, AppError>;
    async fn count_active(&self, ids: &[Uuid]) -> Result<i64, AppError>;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CountByClassroomsRequest<'a> {
    classroom_ids: &'a [Uuid],
    semester_id: Uuid,
}

#[derive(Serialize)]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

#[derive(Deserialize)]
struct CountWire {
    count: i64,
}

pub struct HttpEnrollmentLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpEnrollmentLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl EnrollmentLookupPort for HttpEnrollmentLookup {
    async fn find_summary(&self, id: Uuid) -> Result<Option<EnrollmentSummary>, AppError> {
        let path = format!("/student-enrollments/summary/{id}");
        self.client.get_data(&self.base_url, &path).await
    }

    async fn find_active_by_student(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError> {
        let path = match semester_id {
            Some(sem) => format!("/student-enrollments/active/{student_id}?semesterId={sem}"),
            None => format!("/student-enrollments/active/{student_id}"),
        };
        self.client.get_data(&self.base_url, &path).await
    }

    async fn search(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.client
            .post_data(&self.base_url, "/student-enrollments/search", query)
            .await
    }

    async fn count_by_classrooms(
        &self,
        classroom_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomEnrollmentCount>, AppError> {
        let unique = dedup_uuids(classroom_ids.iter().copied());
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(CLASSROOM_COUNT_BATCH_LIMIT) {
            let body = CountByClassroomsRequest {
                classroom_ids: chunk,
                semester_id,
            };
            let batch: Vec<ClassroomEnrollmentCount> = self
                .client
                .post_data(
                    &self.base_url,
                    "/student-enrollments/count-by-classrooms",
                    &body,
                )
                .await?;
            out.extend(batch);
        }
        Ok(out)
    }

    async fn list_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        limit: Option<i64>,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        let params: Vec<String> = [
            semester_id.map(|sem| format!("semesterId={sem}")),
            limit.map(|val| format!("limit={val}")),
            Some("includePersonalData=true".to_owned()),
        ]
        .into_iter()
        .flatten()
        .collect();
        let base = format!("/student-enrollments/by-classroom/{classroom_id}");
        let path = if params.is_empty() {
            base
        } else {
            format!("{base}?{}", params.join("&"))
        };
        self.client.get_data(&self.base_url, &path).await
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EnrollmentSummary>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/student-enrollments/by-ids",
            ids,
            ENROLLMENT_IDS_BATCH_LIMIT,
        )
        .await
    }

    async fn count_active(&self, ids: &[Uuid]) -> Result<i64, AppError> {
        let unique = dedup_uuids(ids.iter().copied());
        if unique.is_empty() {
            return Ok(0);
        }
        let mut total = 0_i64;
        for chunk in unique.chunks(ENROLLMENT_IDS_BATCH_LIMIT) {
            let resp: CountWire = self
                .client
                .post_data(
                    &self.base_url,
                    "/student-enrollments/count-active",
                    &IdsRequest { ids: chunk },
                )
                .await?;
            total += resp.count;
        }
        Ok(total)
    }
}
