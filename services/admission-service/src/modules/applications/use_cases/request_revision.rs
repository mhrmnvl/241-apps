use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applicant::ApplicationDetailDto;
use crate::modules::applications::repo::commands::set_revision_needed_tx;
use crate::modules::notifications;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionNotificationType;
use crate::state::AdmissionState;

pub(in crate::modules::applications) async fn execute(
    state: &AdmissionState,
    application_id: Uuid,
    actor_id: Uuid,
    raw_note: &str,
) -> Result<ApplicationDetailDto, AppError> {
    let note = raw_note.trim();
    if note.is_empty() {
        return Err(AppError::bad_request("Catatan revisi wajib diisi"));
    }

    set_revision_needed_tx(&state.pool, application_id, note).await?;

    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Formulir perlu diperbaiki",
        &format!(
            "Panitia mengembalikan formulir Anda untuk diperbaiki. Catatan panitia: {note}. Setelah diperbaiki, kirim kembali formulir Anda."
        ),
    )
    .await?;

    let actor = actor_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.application.request_revision",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "note": note })),
    )
    .await;

    load_admin_detail(state, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pendaftar tidak ditemukan"))
}
