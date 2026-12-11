use platform_core::error::AppError;
use uuid::Uuid;

use super::best_effort_delete_s3;
use crate::modules::applicant::domain::dto::AdmissionAttachmentDto;
use crate::modules::applicant::repo::models::ApplicationRef;
use crate::modules::applicant::repo::reader_refs::{
    find_application_ref_by_id, find_application_ref_by_user,
};
use crate::modules::applicant::repo::writer_uploads::save_attachment_tx;
use crate::modules::files::SaveFileRecordInput;
use crate::shared::enums::is_editable;
use crate::shared::upload::validate_admission_document;
use crate::state::AdmissionState;

async fn upload_for_ref(
    state: &AdmissionState,
    app: ApplicationRef,
    uploaded_by: Uuid,
    file: Option<(String, Vec<u8>)>,
) -> Result<AdmissionAttachmentDto, AppError> {
    let (raw_name, raw_bytes) = file
        .ok_or_else(|| AppError::bad_request_code("EMPTY_FILE", "Berkas unggahan wajib diisi"))?;
    let uploaded = validate_admission_document(&raw_name, raw_bytes)?;
    let size_bytes = i32::try_from(uploaded.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran berkas melebihi batas"))?;

    if !is_editable(app.status) {
        return Err(AppError::conflict(
            "APPLICATION_NOT_EDITABLE",
            "Lampiran hanya bisa diunggah saat formulir masih draf atau diminta revisi",
        ));
    }

    let filename = format!("{}.{}", Uuid::new_v4(), uploaded.extension);
    let storage_key = format!("admission/attachments/{filename}");
    state
        .storage
        .put(&storage_key, uploaded.bytes, uploaded.mime_type)
        .await?;

    let record = SaveFileRecordInput {
        uploaded_by: Some(uploaded_by),
        application_id: Some(app.id),
        filename,
        original_name: uploaded.original_name,
        mime_type: uploaded.mime_type.to_owned(),
        size_bytes,
        storage_key: storage_key.clone(),
    };
    match save_attachment_tx(&state.pool, app.id, &record).await {
        Ok(id) => Ok(AdmissionAttachmentDto { id }),
        Err(err) => {
            best_effort_delete_s3(state, &storage_key).await;
            Err(err)
        }
    }
}

pub async fn upload_my_attachment(
    state: &AdmissionState,
    user_id: Uuid,
    file: Option<(String, Vec<u8>)>,
) -> Result<AdmissionAttachmentDto, AppError> {
    let app = find_application_ref_by_user(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    upload_for_ref(state, app, user_id, file).await
}

pub async fn upload_attachment_for_application(
    state: &AdmissionState,
    application_id: Uuid,
    uploaded_by: Uuid,
    file: Option<(String, Vec<u8>)>,
) -> Result<AdmissionAttachmentDto, AppError> {
    let app = find_application_ref_by_id(&state.pool, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    upload_for_ref(state, app, uploaded_by, file).await
}
