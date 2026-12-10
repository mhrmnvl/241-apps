use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde_json::json;
use uuid::Uuid;

use crate::modules::document_types::domain::{
    DocumentTypeRow, resolve_late_due_months, resolve_requirement,
};
use crate::modules::document_types::dto::{DocumentTypeDto, UpdateDocumentTypeRequest};
use crate::modules::document_types::repo;
use crate::modules::verification;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionDocumentRequirement;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::state::AdmissionState;

fn resolve_update_fields(
    existing: &DocumentTypeRow,
    req: UpdateDocumentTypeRequest,
) -> Result<(String, AdmissionDocumentRequirement, Option<i32>, bool), AppError> {
    let name = match req.name {
        Some(raw) => require_trimmed_non_empty(
            &raw,
            100,
            "Nama jenis berkas wajib diisi",
            "Nama jenis berkas maksimal 100 karakter",
        )?,
        None => existing.name.clone(),
    };
    let effective_req =
        resolve_requirement(req.requirement, req.is_required).unwrap_or(existing.requirement);
    let raw_months = match req.late_due_months {
        PatchField::Set(m) => Some(m),
        PatchField::Clear => None,
        PatchField::Unchanged => {
            if existing.requirement == AdmissionDocumentRequirement::Later
                && effective_req == AdmissionDocumentRequirement::Later
            {
                existing.late_due_months
            } else {
                None
            }
        }
    };
    let late_due_months = resolve_late_due_months(effective_req, raw_months)?;
    let is_active = req.is_active.unwrap_or(existing.is_active);
    Ok((name, effective_req, late_due_months, is_active))
}

async fn recheck_submitted_applications(state: &AdmissionState) -> Result<(), AppError> {
    let app_ids = repo::reader::find_submitted_application_ids(&state.pool).await?;
    for app_id in app_ids {
        let _ = verification::verify_when_ready(state, app_id, None).await;
    }
    Ok(())
}

pub(in crate::modules::document_types) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
    req: UpdateDocumentTypeRequest,
) -> Result<DocumentTypeDto, AppError> {
    let existing = repo::reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis berkas tidak ditemukan"))?;
    let (name, requirement, late_due_months, is_active) = resolve_update_fields(&existing, req)?;

    if repo::reader::name_taken(&state.pool, &name, Some(id)).await? {
        return Err(AppError::conflict(
            "DUPLICATE_DOCUMENT_TYPE",
            "Nama jenis berkas sudah ada",
        ));
    }

    let updated = repo::writer::update_document_type(
        &state.pool,
        id,
        &name,
        requirement,
        late_due_months,
        is_active,
    )
    .await?;

    if existing.requirement == AdmissionDocumentRequirement::Required
        && updated.requirement != AdmissionDocumentRequirement::Required
    {
        recheck_submitted_applications(state).await?;
    }

    let actor_str = actor_id.to_string();
    let res_id = updated.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.document_type.update",
        "admission_document_types",
        Some(&res_id),
        Some(json!({ "code": updated.code, "requirement": updated.requirement })),
    )
    .await;
    Ok(DocumentTypeDto::from(updated))
}
