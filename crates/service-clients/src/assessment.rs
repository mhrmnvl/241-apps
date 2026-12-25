use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use reqwest::{Method, Response};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::provider::Provider;
use crate::{MAX_BATCH_IDS, fetch_in_batches};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardAverage {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub total_average: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReceiveExamScoreRequest {
    pub exam_session_id: Uuid,
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    #[serde(default)]
    pub student_name: Option<String>,
    #[serde(default)]
    pub student_nis: Option<String>,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    #[serde(default)]
    pub event_id: Option<Uuid>,
    #[serde(default)]
    pub event_name: Option<String>,
    #[serde(default)]
    pub exam_type: Option<String>,
    pub raw_score: f64,
    pub max_score: f64,
    pub score: f64,
    pub graded_at: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EnrollmentIds {
    enrollment_ids: Vec<Uuid>,
}

pub struct AssessmentClient {
    provider: Provider,
}

impl AssessmentClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
        }
    }

    pub async fn report_card_averages(
        &self,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<ReportCardAverage>, AppError> {
        fetch_in_batches(enrollment_ids, MAX_BATCH_IDS, |enrollment_ids| {
            self.provider
                .post_nested("/report-cards/averages", EnrollmentIds { enrollment_ids })
        })
        .await
    }

    pub async fn publish_exam_score(
        &self,
        score: &ReceiveExamScoreRequest,
    ) -> Result<Response, reqwest::Error> {
        let request = self.provider.request(Method::POST, "/exam-scores");
        let response = request.json(score).send().await;
        response.map_err(reqwest::Error::without_url)
    }
}
