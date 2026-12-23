use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applicant::ApplicationDetailDto;
use crate::modules::applications::repo::decision_commands::set_rejected_tx;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub async fn reject_application(
    state: &AdmissionState,
    application_id: Uuid,
    raw_reason: &str,
    admin_id: Uuid,
    only_verified: bool,
) -> Result<ApplicationDetailDto, AppError> {
    let reason = raw_reason.trim();
    if reason.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "rejectReason"));
    }

    set_rejected_tx(&state.pool, application_id, admin_id, reason, only_verified).await?;

    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.application.reject",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "reason": reason, "onlyVerified": only_verified })),
    )
    .await;

    load_admin_detail(state, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("APPLICANT_NOT_FOUND"))
}
