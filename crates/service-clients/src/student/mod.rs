mod enrollments;
mod types;

use std::collections::HashMap;

use reqwest::{Method, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::json;
use service_kit::error::AppError;
use service_kit::service_client::{Page, ServiceClient};
use uuid::Uuid;

pub use types::*;

use crate::provider::{Codes, Provider, with_query};
use crate::{MAX_BATCH_IDS, fetch_in_batches};

const CODES: Codes = Codes {
    unavailable: "STUDENT_SERVICE_UNAVAILABLE",
    refused: "STUDENT_SERVICE_REFUSED",
};
const FORWARDED: [StatusCode; 4] = [
    StatusCode::BAD_REQUEST,
    StatusCode::FORBIDDEN,
    StatusCode::NOT_FOUND,
    StatusCode::CONFLICT,
];

pub struct StudentClient {
    provider: Provider,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserIds {
    user_ids: Vec<Uuid>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ParticipantNumbers {
    semester_id: Uuid,
    student_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
struct ParticipantNumber {
    number: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParticipantNumberEntry {
    student_id: Uuid,
    number: String,
}

fn options_path(query: &StudentOptionsQuery) -> String {
    let search = query.search.as_deref().map(str::trim);
    with_query(
        "/students/options",
        &[
            (
                "search",
                search.filter(|text| !text.is_empty()).map(str::to_owned),
            ),
            ("status", query.status.clone()),
            ("gradeId", query.grade_id.map(|id| id.to_string())),
            ("classroomId", query.classroom_id.map(|id| id.to_string())),
        ],
    )
}

impl StudentClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
        }
    }

    pub async fn by_user(&self, user_id: Uuid) -> Result<StudentByUser, AppError> {
        self.provider
            .get(&format!("/students/by-user/{user_id}"))
            .await
    }

    pub async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        self.provider.by_ids("/students/by-ids", ids).await
    }

    pub async fn by_user_ids(&self, user_ids: &[Uuid]) -> Result<Vec<StudentOption>, AppError> {
        fetch_in_batches(user_ids, MAX_BATCH_IDS, |user_ids| {
            self.provider
                .post_nested("/students/by-user-ids", UserIds { user_ids })
        })
        .await
    }

    pub async fn find_options(
        &self,
        query: &StudentOptionsQuery,
        limit: Option<u32>,
    ) -> Result<Vec<StudentOption>, AppError> {
        let limit = [("limit", limit.map(|limit| limit.to_string()))];
        self.provider
            .get_nested(&with_query(&options_path(query), &limit))
            .await
    }

    pub async fn options_page(
        &self,
        query: &StudentOptionsQuery,
        page: i64,
        limit: i64,
    ) -> Result<Page<StudentOption>, AppError> {
        self.provider.page(&options_path(query), page, limit).await
    }

    pub async fn all_options(
        &self,
        query: &StudentOptionsQuery,
    ) -> Result<Vec<StudentOption>, AppError> {
        self.provider.all_pages(&options_path(query)).await
    }

    pub async fn active_directory(&self) -> Result<Vec<StudentRef>, AppError> {
        self.provider.get("/students/directory?status=ACTIVE").await
    }

    pub async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError> {
        self.provider
            .by_ids_nested("/students/personal-data/by-ids", ids)
            .await
    }

    pub async fn public_summary(&self) -> Result<SchoolStudentSnapshot, AppError> {
        self.provider.get("/students/public-summary").await
    }

    pub async fn participant_number(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        let path =
            format!("/students/by-id/{student_id}/participant-number?semesterId={semester_id}");
        let found: ParticipantNumber = self.provider.get(&path).await?;
        Ok(found.number)
    }

    pub async fn participant_numbers(
        &self,
        student_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<HashMap<Uuid, String>, AppError> {
        let found: Vec<ParticipantNumberEntry> =
            fetch_in_batches(student_ids, MAX_BATCH_IDS, |student_ids| {
                let body = ParticipantNumbers {
                    semester_id,
                    student_ids,
                };
                self.provider
                    .post("/students/participant-numbers/lookup", body)
            })
            .await?;
        Ok(found
            .into_iter()
            .map(|entry| (entry.student_id, entry.number))
            .collect())
    }

    pub async fn issue_participant_numbers(
        &self,
        semester_id: Uuid,
    ) -> Result<IssueParticipantNumbersResult, AppError> {
        let body = json!({ "semesterId": semester_id });
        self.provider
            .post_nested("/students/participant-numbers/issue", body)
            .await
    }

    pub async fn count_parents_by_occupation(&self, occupation_id: Uuid) -> Result<i64, AppError> {
        self.provider
            .count(&format!("/parents/count-by-occupation/{occupation_id}"))
            .await
    }

    pub async fn enroll<T: Serialize + Sync>(
        &self,
        input: &T,
        bearer: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        let path = "/students/enroll";
        let request = self.provider.request_as(bearer, Method::POST, path);
        let response = CODES.send(request.json(input), path).await?;
        CODES
            .read(CODES.accept(response, path, &FORWARDED).await?, path)
            .await
    }

    pub async fn save_nis(
        &self,
        students: &[StudentNis],
        bearer: &str,
    ) -> Result<Vec<Uuid>, AppError> {
        let path = "/students/nis";
        let request = self.provider.request_as(bearer, Method::PUT, path);
        let response = CODES
            .send(request.json(&json!({ "students": students })), path)
            .await?;
        CODES
            .read(CODES.accept(response, path, &FORWARDED).await?, path)
            .await
    }
}
