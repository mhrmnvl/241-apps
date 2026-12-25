use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;

const DEFAULT_RESEND_BASE_URL: &str = "https://api.resend.com";

#[async_trait]
pub trait EmailSenderPort: Send + Sync {
    async fn send_email(&self, to: &str, subject: &str, html: &str) -> bool;
}

#[derive(Clone)]
pub struct ResendEmailClient {
    http: reqwest::Client,
    api_key: Option<String>,
    from_email: String,
    is_prod: bool,
    base_url: String,
    timeout: Duration,
}

#[derive(Serialize)]
struct ResendPayload<'a> {
    from: &'a str,
    to: [&'a str; 1],
    subject: &'a str,
    html: &'a str,
}

impl ResendEmailClient {
    pub fn new(
        http: reqwest::Client,
        api_key: Option<String>,
        from_email: String,
        is_prod: bool,
    ) -> Self {
        Self {
            http,
            api_key,
            from_email,
            is_prod,
            base_url: DEFAULT_RESEND_BASE_URL.to_owned(),
            timeout: Duration::from_secs(10),
        }
    }

    #[must_use]
    pub fn with_base_url(mut self, base_url: &str) -> Self {
        base_url
            .trim_end_matches('/')
            .clone_into(&mut self.base_url);
        self
    }
}

#[async_trait]
impl EmailSenderPort for ResendEmailClient {
    async fn send_email(&self, to: &str, subject: &str, html: &str) -> bool {
        let Some(api_key) = self.api_key.as_deref() else {
            tracing::warn!(to, subject, "RESEND_API_KEY unset; email not sent");
            return !self.is_prod;
        };

        let url = format!("{}/emails", self.base_url);
        let payload = ResendPayload {
            from: &self.from_email,
            to: [to],
            subject,
            html,
        };
        let resp = match self
            .http
            .post(&url)
            .timeout(self.timeout)
            .bearer_auth(api_key)
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(err) => {
                tracing::error!(error = %err, "resend email request failed");
                return false;
            }
        };

        if !resp.status().is_success() {
            tracing::error!(status = resp.status().as_u16(), "resend rejected email");
            return false;
        }
        true
    }
}
