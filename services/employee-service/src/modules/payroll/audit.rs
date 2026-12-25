use axum::extract::OriginalUri;
use axum::http::Method;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::{Value, json};

pub const PAYROLL_AUDIT_RESOURCE: &str = "payroll";
pub const ACTION_RUN_CREATE: &str = "payroll.run.create";
pub const ACTION_RUN_RECALCULATE: &str = "payroll.run.recalculate";
pub const ACTION_RUN_SUBMIT: &str = "payroll.run.submit";
pub const ACTION_RUN_APPROVE: &str = "payroll.run.approve";
pub const ACTION_PAYSLIP_READ: &str = "payroll.payslip.read";
pub const ACTION_PAYSLIP_READ_OWN: &str = "payroll.payslip.read-own";
pub const ACTION_PAYSLIP_DENIED: &str = "payroll.payslip.denied";

pub async fn record_payroll_audit(
    client: &dyn AuditLogClient,
    action: &str,
    actor_id: Option<&str>,
    resource_id: Option<&str>,
    metadata: Value,
) {
    safe_write_audit(
        client,
        AuditLogEntry {
            user_id: actor_id.map(str::to_owned),
            action: action.to_owned(),
            resource: PAYROLL_AUDIT_RESOURCE.to_owned(),
            resource_id: resource_id.map(str::to_owned),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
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
        ACTION_PAYSLIP_DENIED,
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
