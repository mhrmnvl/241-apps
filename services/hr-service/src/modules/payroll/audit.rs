use axum::extract::OriginalUri;
use axum::http::Method;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::{AuditLogClient, audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::{Value, json};

pub async fn record_payroll_audit(
    client: &dyn AuditLogClient,
    action: &str,
    actor_id: Option<&str>,
    resource_id: Option<&str>,
    metadata: Value,
) {
    audit(
        client,
        actor_id.map(str::to_owned),
        action,
        resource_id.map(str::to_owned),
        Some(metadata),
    )
    .await;
}

pub async fn record_payroll_denied(
    client: &dyn AuditLogClient,
    actor_id: Option<&str>,
    resource_id: Option<&str>,
    uri: &OriginalUri,
    method: &Method,
) {
    let valid_id = resource_id.filter(|id| uuid::Uuid::parse_str(id).is_ok());
    record_payroll_audit(
        client,
        "payroll-payslips.read-denied",
        actor_id,
        valid_id,
        json!({
            "path": uri.0.to_string(),
            "method": method.as_str(),
        }),
    )
    .await;
}

pub async fn assert_payroll_permission(
    client: &dyn AuditLogClient,
    user: &AuthenticatedUser,
    required: &[&str],
    resource_id: Option<&str>,
    uri: &OriginalUri,
    method: &Method,
) -> Result<(), AppError> {
    if let Err(err) = assert_permissions(user, required) {
        record_payroll_denied(client, Some(&user.user_id), resource_id, uri, method).await;
        return Err(err);
    }
    Ok(())
}
