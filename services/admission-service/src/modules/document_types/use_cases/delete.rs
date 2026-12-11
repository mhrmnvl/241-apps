use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::document_types::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::document_types) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let existing = repo::reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis berkas tidak ditemukan"))?;
    if existing.document_count > 0 {
        return Err(AppError::conflict(
            "DOCUMENT_TYPE_IN_USE",
            "Jenis berkas sudah dipakai, nonaktifkan saja",
        ));
    }
    repo::writer::delete_document_type(&state.pool, id).await?;

    let actor_str = actor_id.to_string();
    let res_id = existing.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.document_type.delete",
        "admission_document_types",
        Some(&res_id),
        Some(json!({ "code": existing.code })),
    )
    .await;
    Ok(())
}
