use std::time::Duration;

use async_trait::async_trait;
use platform_core::provisioning::PROVISIONING_HEADER;

use crate::shared::score_payload::ExamScorePayload;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishOutcome {
    Sent,
    Retry(String),
    Rejected(String),
}

#[async_trait]
pub trait ScorePublisherPort: Send + Sync {
    async fn publish(&self, payload: &ExamScorePayload) -> PublishOutcome;
}

pub struct HttpScorePublisher {
    http: reqwest::Client,
    base_url: String,
    provisioning_token: String,
    timeout: Duration,
}

impl HttpScorePublisher {
    pub fn new(
        http: reqwest::Client,
        base_url: &str,
        provisioning_token: String,
        timeout: Duration,
    ) -> Self {
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_owned(),
            provisioning_token,
            timeout,
        }
    }
}

#[async_trait]
impl ScorePublisherPort for HttpScorePublisher {
    async fn publish(&self, payload: &ExamScorePayload) -> PublishOutcome {
        let url = format!("{}/exam-scores", self.base_url);
        let resp = match self
            .http
            .post(&url)
            .header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .json(payload)
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(err) => {
                tracing::warn!(url = %url, error = %err, "assessment-service score publish failed");
                return PublishOutcome::Retry("assessment-service could not be reached".to_owned());
            }
        };
        let status = resp.status();
        if status.is_success() {
            return PublishOutcome::Sent;
        }
        let code = status.as_u16();
        if matches!(code, 409 | 429) || status.is_server_error() {
            return PublishOutcome::Retry(format!("assessment-service answered {code}"));
        }
        PublishOutcome::Rejected(format!("assessment-service refused with {code}"))
    }
}
