use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;

use crate::change_log::mark_change_recorded;
use crate::error::AppError;
use crate::provisioning::PROVISIONING_HEADER;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEntry {
    pub user_id: Option<String>,
    pub action: String,
    pub resource: String,
    pub resource_id: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[async_trait]
pub trait AuditLogClient: Send + Sync {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError>;
}

pub struct HttpAuditLogClient {
    http: reqwest::Client,
    base_url: String,
    provisioning_token: String,
    timeout: Duration,
}

impl HttpAuditLogClient {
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
impl AuditLogClient for HttpAuditLogClient {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let url = format!("{}/audit-logs", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .json(&entry)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "identity-service audit request failed");
                AppError::service_unavailable("AUDIT_LOG_UNREACHABLE")
            })?;

        if !resp.status().is_success() {
            tracing::error!(
                status = resp.status().as_u16(),
                "identity-service rejected /audit-logs"
            );
            return Err(AppError::service_unavailable("AUDIT_LOG_REJECTED"));
        }
        Ok(())
    }
}

pub async fn audit(
    client: &dyn AuditLogClient,
    user_id: Option<String>,
    action: &str,
    resource_id: Option<String>,
    metadata: Option<serde_json::Value>,
) {
    let resource = action
        .rsplit_once('.')
        .map_or(action, |(resource, _)| resource);
    let entry = AuditLogEntry {
        user_id,
        action: action.to_owned(),
        resource: resource.to_owned(),
        resource_id,
        metadata,
        ip_address: None,
        user_agent: None,
    };
    safe_write_audit(client, entry).await;
}

pub(crate) async fn safe_write_audit(client: &dyn AuditLogClient, entry: AuditLogEntry) {
    mark_change_recorded();
    let action = entry.action.clone();
    let resource_id = entry.resource_id.clone();
    if let Err(err) = client.create(entry).await {
        tracing::error!(
            action = %action,
            resource_id = resource_id.as_deref().unwrap_or("unknown"),
            error = %err,
            "post-commit audit write failed"
        );
    }
}
