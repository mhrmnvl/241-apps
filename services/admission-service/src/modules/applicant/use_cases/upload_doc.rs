use platform_core::error::AppError;
use platform_core::storage::{delete_or_log, upload_guard::file_too_large};
use uuid::Uuid;

use crate::modules::applicant::domain::dto_parts::AdmissionDocumentDto;
use crate::modules::applicant::repo::models::{ApplicationRef, SaveDocumentDbInput};
use crate::modules::applicant::repo::reader_refs::{
    find_application_ref_by_id, find_application_ref_by_user,
};
use crate::modules::applicant::repo::writer_uploads::save_document_tx;
use crate::modules::document_types::find_active_by_code;
use crate::shared::enums::is_editable;
use crate::shared::upload::{MAX_UPLOAD_BYTES, validate_admission_document};
use crate::state::AdmissionState;

async fn upload_for_ref(
    state: &AdmissionState,
    app: ApplicationRef,
    uploaded_by_id: Uuid,
    type_code: &str,
    file: Option<(String, Vec<u8>)>,
) -> Result<AdmissionDocumentDto, AppError> {
    let (raw_name, raw_bytes) = file.ok_or_else(|| AppError::bad_request("EMPTY_FILE"))?;
    let uploaded = validate_admission_document(&raw_name, raw_bytes)?;
    let size_bytes =
        i32::try_from(uploaded.size_bytes).map_err(|_| file_too_large(MAX_UPLOAD_BYTES))?;

    if !is_editable(app.status) {
        return Err(AppError::conflict("APPLICATION_NOT_EDITABLE"));
    }

    let doc_type = find_active_by_code(&state.pool, type_code)
        .await?
        .ok_or_else(|| {
            AppError::not_found("UNKNOWN_DOCUMENT_TYPE").with("documentType", type_code)
        })?;

    let filename = format!("{}.{}", Uuid::new_v4(), uploaded.extension);
    let storage_key = format!("admission/documents/{}/{filename}", doc_type.code);
    state
        .storage
        .put(&storage_key, uploaded.bytes, uploaded.mime_type)
        .await?;

    let db_input = SaveDocumentDbInput {
        application_id: app.id,
        document_type_id: doc_type.id,
        uploaded_by_id,
        filename,
        original_name: uploaded.original_name,
        mime_type: uploaded.mime_type.to_owned(),
        size_bytes,
        storage_key: storage_key.clone(),
    };
    match save_document_tx(&state.pool, &db_input).await {
        Ok(dto) => Ok(dto),
        Err(err) => {
            delete_or_log(state.storage.as_ref(), &storage_key, "unsaved document").await;
            Err(err)
        }
    }
}

pub(crate) async fn upload_my_document(
    state: &AdmissionState,
    user_id: Uuid,
    type_code: &str,
    file: Option<(String, Vec<u8>)>,
) -> Result<AdmissionDocumentDto, AppError> {
    let app = find_application_ref_by_user(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("APPLICATION_NOT_FOUND"))?;
    upload_for_ref(state, app, user_id, type_code, file).await
}

pub(crate) async fn upload_document_for_application(
    state: &AdmissionState,
    application_id: Uuid,
    uploaded_by_id: Uuid,
    type_code: &str,
    file: Option<(String, Vec<u8>)>,
) -> Result<AdmissionDocumentDto, AppError> {
    let app = find_application_ref_by_id(&state.pool, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("APPLICATION_NOT_FOUND"))?;
    upload_for_ref(state, app, uploaded_by_id, type_code, file).await
}
