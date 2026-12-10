use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::document_types::domain::{
    document_type_code, resolve_late_due_months, resolve_requirement,
};
use crate::modules::document_types::dto::{CreateDocumentTypeRequest, DocumentTypeDto};
use crate::modules::document_types::repo;
use crate::shared::audit::record_audit;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::state::AdmissionState;

pub(in crate::modules::document_types) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    req: CreateDocumentTypeRequest,
) -> Result<DocumentTypeDto, AppError> {
    let name = require_trimmed_non_empty(
        &req.name,
        100,
        "Nama jenis berkas wajib diisi",
        "Nama jenis berkas maksimal 100 karakter",
    )?;
    let requirement = resolve_requirement(req.requirement, req.is_required)
        .ok_or_else(|| AppError::bad_request("Sifat berkas wajib dipilih"))?;
    let late_due_months = resolve_late_due_months(requirement, req.late_due_months)?;

    if repo::reader::name_taken(&state.pool, &name, None).await? {
        return Err(AppError::conflict(
            "DUPLICATE_DOCUMENT_TYPE",
            "Nama jenis berkas sudah ada",
        ));
    }

    let (codes, max_order) = tokio::try_join!(
        repo::reader::find_all_codes(&state.pool),
        repo::reader::max_sort_order(&state.pool)
    )?;
    let code = document_type_code(&name, &codes);
    let created = repo::writer::create_document_type(
        &state.pool,
        &code,
        &name,
        requirement,
        late_due_months,
        max_order + 1,
        req.is_active,
    )
    .await?;

    let actor_str = actor_id.to_string();
    let res_id = created.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.document_type.create",
        "admission_document_types",
        Some(&res_id),
        Some(json!({ "code": created.code, "name": created.name })),
    )
    .await;
    Ok(DocumentTypeDto::from(created))
}
