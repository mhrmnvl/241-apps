use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::document_types::domain::validate_reorder_ids;
use crate::modules::document_types::dto::{DocumentTypeDto, ReorderDocumentTypesRequest};
use crate::modules::document_types::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::document_types) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    req: ReorderDocumentTypesRequest,
) -> Result<Vec<DocumentTypeDto>, AppError> {
    let existing: Vec<Uuid> = repo::reader::find_all(&state.pool)
        .await?
        .into_iter()
        .map(|row| row.id)
        .collect();
    validate_reorder_ids(&existing, &req.ids)?;
    repo::writer::reorder_document_types(&state.pool, &req.ids).await?;

    let actor_str = actor_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.document_type.reorder",
        "admission_document_types",
        None,
        Some(json!({ "ids": req.ids })),
    )
    .await;

    let rows = repo::reader::find_all(&state.pool).await?;
    Ok(rows.into_iter().map(DocumentTypeDto::from).collect())
}
