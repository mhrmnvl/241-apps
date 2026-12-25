use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::document_types::repo;
use crate::state::AdmissionState;
use platform_core::audit_log::audit;

pub(in crate::modules::document_types) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let existing = repo::reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("DOCUMENT_TYPE_NOT_FOUND"))?;
    if existing.document_count > 0 {
        return Err(AppError::conflict("DOCUMENT_TYPE_IN_USE"));
    }
    repo::writer::delete_document_type(&state.pool, id).await?;

    let actor_str = actor_id.to_string();
    let res_id = existing.id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor_str),
        "admission-document-types.delete",
        Some(res_id),
        Some(json!({ "code": existing.code })),
    )
    .await;
    Ok(())
}
