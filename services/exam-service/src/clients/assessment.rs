use async_trait::async_trait;
use platform_core::service_client::read_refusal;
pub use service_clients::assessment::AssessmentClient as HttpScorePublisher;

use service_clients::assessment::ReceiveExamScoreRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishOutcome {
    Sent,
    Retry(String),
    Rejected(String),
}

#[async_trait]
pub trait ScorePublisherPort: Send + Sync {
    async fn publish(&self, payload: &ReceiveExamScoreRequest) -> PublishOutcome;
}

#[async_trait]
impl ScorePublisherPort for HttpScorePublisher {
    async fn publish(&self, payload: &ReceiveExamScoreRequest) -> PublishOutcome {
        let response = match self.publish_exam_score(payload).await {
            Ok(response) => response,
            Err(err) => {
                tracing::warn!(error = %err, "assessment-service score publish failed");
                return PublishOutcome::Retry("assessment-service could not be reached".to_owned());
            }
        };
        let status = response.status();
        if status.is_success() {
            return PublishOutcome::Sent;
        }
        let code = status.as_u16();
        let refusal = read_refusal(response)
            .await
            .map_or_default(|refusal| format!(" {}: {}", refusal.code, refusal.message));
        if matches!(code, 409 | 429) || status.is_server_error() {
            return PublishOutcome::Retry(format!("assessment-service answered {code}{refusal}"));
        }
        PublishOutcome::Rejected(format!("assessment-service refused with {code}{refusal}"))
    }
}
