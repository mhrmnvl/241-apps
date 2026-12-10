use platform_core::error::AppError;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applicant::ApplicationDetailDto;
use crate::modules::applications::repo::verify_commands::set_verified_tx;
use crate::modules::notifications;
use crate::modules::verification::{APPLICATION_VERIFIED_MESSAGE, APPLICATION_VERIFIED_TITLE};
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionNotificationType;
use crate::state::AdmissionState;

pub(in crate::modules::applications) async fn execute(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
) -> Result<ApplicationDetailDto, AppError> {
    set_verified_tx(&state.pool, application_id, admin_id).await?;

    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::StatusChange,
        APPLICATION_VERIFIED_TITLE,
        APPLICATION_VERIFIED_MESSAGE,
    )
    .await?;

    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.application.verify",
        "admission_applications",
        Some(&res_id),
        None,
    )
    .await;

    load_admin_detail(state, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pendaftar tidak ditemukan"))
}
