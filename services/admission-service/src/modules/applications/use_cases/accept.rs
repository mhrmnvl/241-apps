use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applicant::ApplicationDetailDto;
use crate::modules::applications::repo::decision_commands::set_accepted_tx;
use crate::modules::notifications;
use crate::shared::enums::AdmissionNotificationType;
use crate::state::AdmissionState;
use platform_core::audit_log::audit;

pub async fn accept_application(
    state: &AdmissionState,
    application_id: Uuid,
    raw_note: Option<&str>,
    admin_id: Uuid,
) -> Result<ApplicationDetailDto, AppError> {
    let clean_note = raw_note
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    set_accepted_tx(&state.pool, application_id, admin_id, clean_note.as_deref()).await?;

    let msg = match clean_note.as_deref() {
        Some(n) => format!(
            "Berdasarkan hasil seleksi, Anda dinyatakan diterima sebagai calon siswa baru. Catatan panitia: {n}. Informasi daftar ulang akan disampaikan melalui akun ini."
        ),
        None => "Berdasarkan hasil seleksi, Anda dinyatakan diterima sebagai calon siswa baru. Informasi daftar ulang akan disampaikan melalui akun ini.".to_owned(),
    };
    notifications::notify_best_effort(
        &state.pool,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Selamat, Anda dinyatakan diterima",
        &msg,
    )
    .await;

    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor),
        "admissions.accept",
        Some(res_id),
        Some(json!({ "note": clean_note })),
    )
    .await;

    load_admin_detail(state, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("APPLICANT_NOT_FOUND"))
}
