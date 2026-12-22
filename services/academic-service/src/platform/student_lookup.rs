use platform_core::ids::dedup_uuids;
use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const STUDENT_BATCH_LIMIT: usize = 500;
const SEMESTER_COUNT_BATCH_LIMIT: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RolloverCounts {
    pub created: i64,
    pub skipped: i64,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn list_students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError>;
    async fn find_active_classroom_id(&self, student_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn count_enrollments_by_classroom(&self, classroom_id: Uuid) -> Result<i64, AppError>;
    async fn count_enrollments_by_semester(&self, semester_id: Uuid) -> Result<i64, AppError>;
    async fn count_enrollments_by_semesters(
        &self,
        semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError>;
    async fn rollover_enrollments(
        &self,
        source_semester_id: Uuid,
        target_semester_id: Uuid,
        classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError>;
    async fn count_parents_by_occupation(&self, occupation_id: Uuid) -> Result<i64, AppError>;
}

pub struct HttpStudentLookup {
    client: ServiceClient,
    rollover_client: ServiceClient,
    base_url: String,
}

impl HttpStudentLookup {
    pub fn new(client: ServiceClient, rollover_client: ServiceClient, base_url: String) -> Self {
        Self {
            client,
            rollover_client,
            base_url,
        }
    }

    async fn get_count(&self, path: &str) -> Result<i64, AppError> {
        let wire: CountWire = self.client.get_data(&self.base_url, path).await?;
        Ok(wire.count)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StudentByUserWire {
    student_id: Option<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActiveEnrollmentWire {
    classroom_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CountWire {
    count: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemesterEnrollmentCountWire {
    semester_id: Uuid,
    count: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SemesterIdsRequest<'a> {
    semester_ids: &'a [Uuid],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RolloverRequest<'a> {
    source_semester_id: Uuid,
    target_semester_id: Uuid,
    classroom_id_map: &'a HashMap<Uuid, Uuid>,
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let path = format!("/students/by-user/{user_id}");
        let wire: StudentByUserWire = self.client.get_data(&self.base_url, &path).await?;
        Ok(wire.student_id)
    }

    async fn list_students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        let unique = dedup_uuids(ids.iter().copied());
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let mut results = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(STUDENT_BATCH_LIMIT) {
            let batch: Vec<StudentRef> = self
                .client
                .post_data(
                    &self.base_url,
                    "/students/by-ids",
                    &IdsRequest { ids: chunk },
                )
                .await?;
            results.extend(batch);
        }
        Ok(results)
    }

    async fn find_active_classroom_id(&self, student_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let path = format!("/student-enrollments/active/{student_id}");
        let wire: Option<ActiveEnrollmentWire> =
            self.client.get_data(&self.base_url, &path).await?;
        Ok(wire.map(|entry| entry.classroom_id))
    }

    async fn count_enrollments_by_classroom(&self, classroom_id: Uuid) -> Result<i64, AppError> {
        let path = format!("/student-enrollments/count-by-classroom/{classroom_id}");
        self.get_count(&path).await
    }

    async fn count_enrollments_by_semester(&self, semester_id: Uuid) -> Result<i64, AppError> {
        let path = format!("/student-enrollments/count-by-semester/{semester_id}");
        self.get_count(&path).await
    }

    async fn count_enrollments_by_semesters(
        &self,
        semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError> {
        let unique = dedup_uuids(semester_ids.iter().copied());
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let mut counts = HashMap::with_capacity(unique.len());
        for chunk in unique.chunks(SEMESTER_COUNT_BATCH_LIMIT) {
            let batch: Vec<SemesterEnrollmentCountWire> = self
                .client
                .post_data(
                    &self.base_url,
                    "/student-enrollments/count-by-semesters",
                    &SemesterIdsRequest {
                        semester_ids: chunk,
                    },
                )
                .await?;
            for row in batch {
                counts.insert(row.semester_id, row.count);
            }
        }
        Ok(counts)
    }

    async fn rollover_enrollments(
        &self,
        source_semester_id: Uuid,
        target_semester_id: Uuid,
        classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError> {
        self.rollover_client
            .post_data(
                &self.base_url,
                "/student-enrollments/rollover",
                &RolloverRequest {
                    source_semester_id,
                    target_semester_id,
                    classroom_id_map,
                },
            )
            .await
    }

    async fn count_parents_by_occupation(&self, occupation_id: Uuid) -> Result<i64, AppError> {
        let path = format!("/parents/count-by-occupation/{occupation_id}");
        self.get_count(&path).await
    }
}
