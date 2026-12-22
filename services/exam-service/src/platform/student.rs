use platform_core::ids::dedup_uuids;
use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::post_ids_chunked;

pub const STUDENT_BATCH_CHUNK_SIZE: usize = 500;
pub const PARTICIPANT_NUMBER_LOOKUP_CHUNK_SIZE: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveEnrollment {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueParticipantNumbersResult {
    pub issued: usize,
    pub skipped: Vec<Uuid>,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError>;
    async fn find_active_enrollment(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<ActiveEnrollment>, AppError>;
    async fn list_active_enrollments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<ActiveEnrollment>, AppError>;
    async fn find_participant_number(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<String>, AppError>;
    async fn lookup_participant_numbers(
        &self,
        student_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<HashMap<Uuid, String>, AppError>;
    async fn issue_participant_numbers(
        &self,
        semester_id: Uuid,
    ) -> Result<IssueParticipantNumbersResult, AppError>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StudentByUserWire {
    student_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct ParticipantNumberWire {
    number: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParticipantNumberEntryWire {
    student_id: Uuid,
    number: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LookupParticipantNumbersRequest<'a> {
    semester_id: Uuid,
    student_ids: &'a [Uuid],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IssueParticipantNumbersRequest {
    semester_id: Uuid,
}

pub struct HttpStudentLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpStudentLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let resp: Option<StudentByUserWire> = self
            .client
            .get_data(&self.base_url, &format!("/students/by-user/{user_id}"))
            .await?;
        Ok(resp.and_then(|row| row.student_id))
    }

    async fn students_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/students/by-ids",
            ids,
            STUDENT_BATCH_CHUNK_SIZE,
        )
        .await
    }

    async fn find_active_enrollment(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<ActiveEnrollment>, AppError> {
        let path = match semester_id {
            Some(sem) => format!("/student-enrollments/active/{student_id}?semesterId={sem}"),
            None => format!("/student-enrollments/active/{student_id}"),
        };
        self.client.get_data(&self.base_url, &path).await
    }

    async fn list_active_enrollments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<ActiveEnrollment>, AppError> {
        let path = format!(
            "/student-enrollments/by-classroom/{classroom_id}?semesterId={semester_id}&limit=500"
        );
        self.client.get_data(&self.base_url, &path).await
    }

    async fn find_participant_number(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        let path =
            format!("/students/by-id/{student_id}/participant-number?semesterId={semester_id}");
        let resp: Option<ParticipantNumberWire> =
            self.client.get_data(&self.base_url, &path).await?;
        Ok(resp.and_then(|row| row.number))
    }

    async fn lookup_participant_numbers(
        &self,
        student_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<HashMap<Uuid, String>, AppError> {
        let unique = dedup_uuids(student_ids.iter().copied());
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let mut out = HashMap::with_capacity(unique.len());
        for chunk in unique.chunks(PARTICIPANT_NUMBER_LOOKUP_CHUNK_SIZE) {
            let entries: Vec<ParticipantNumberEntryWire> = self
                .client
                .post_data(
                    &self.base_url,
                    "/students/participant-numbers/lookup",
                    &LookupParticipantNumbersRequest {
                        semester_id,
                        student_ids: chunk,
                    },
                )
                .await?;
            for entry in entries {
                out.insert(entry.student_id, entry.number);
            }
        }
        Ok(out)
    }

    async fn issue_participant_numbers(
        &self,
        semester_id: Uuid,
    ) -> Result<IssueParticipantNumbersResult, AppError> {
        self.client
            .post_data(
                &self.base_url,
                "/students/participant-numbers/issue",
                &IssueParticipantNumbersRequest { semester_id },
            )
            .await
    }
}
