use platform_core::error::AppError;
use platform_core::patch::PatchField;
use platform_core::storage::{delete_or_log, upload_guard::file_too_large};
use serde_json::json;
use uuid::Uuid;

use crate::modules::downloads::domain::{
    DownloadRow, clean_description, download_storage_key, parse_is_active, validate_title,
};
use crate::modules::downloads::dto::DownloadAdminDto;
use crate::modules::downloads::repo;
use crate::modules::downloads::repo::writer::{ReplacementFile, UpdateDownloadPatch};
use crate::shared::audit::record_audit;
use crate::shared::upload::{MAX_UPLOAD_BYTES, UploadedFile, validate_pdf_upload};
use crate::state::AdmissionState;

pub(in crate::modules::downloads) struct UpdateDownloadInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub is_active: Option<String>,
    pub file: Option<(String, Vec<u8>)>,
}

struct ParsedUpdate {
    title: Option<String>,
    description: PatchField<String>,
    is_active: Option<bool>,
    pdf: Option<(UploadedFile, i32)>,
}

fn parse_update_input(input: UpdateDownloadInput) -> Result<ParsedUpdate, AppError> {
    let title = input.title.as_deref().map(validate_title).transpose()?;
    let description = match input.description.as_deref() {
        None => PatchField::Unchanged,
        Some(raw) => match clean_description(raw)? {
            Some(clean) => PatchField::Set(clean),
            None => PatchField::Clear,
        },
    };
    let is_active = match input.is_active.as_deref() {
        Some(raw) => parse_is_active(raw)?,
        None => None,
    };
    let pdf = match input.file {
        Some((name, bytes)) => {
            let validated = validate_pdf_upload(&name, bytes)?;
            let size = i32::try_from(validated.size_bytes)
                .map_err(|_| file_too_large(MAX_UPLOAD_BYTES))?;
            Some((validated, size))
        }
        None => None,
    };
    Ok(ParsedUpdate {
        title,
        description,
        is_active,
        pdf,
    })
}

async fn upload_replacement_pdf(
    state: &AdmissionState,
    pdf: Option<(UploadedFile, i32)>,
) -> Result<Option<(String, String, i32)>, AppError> {
    let Some((file, size)) = pdf else {
        return Ok(None);
    };
    let new_key = download_storage_key(Uuid::new_v4());
    state
        .storage
        .put(&new_key, file.bytes, file.mime_type)
        .await?;
    Ok(Some((new_key, file.original_name, size)))
}

async fn save_with_optional_pdf(
    state: &AdmissionState,
    id: Uuid,
    parsed: ParsedUpdate,
) -> Result<(DownloadRow, bool), AppError> {
    let uploaded = upload_replacement_pdf(state, parsed.pdf).await?;
    let patch = UpdateDownloadPatch {
        title: parsed.title.as_deref(),
        description: &parsed.description,
        is_active: parsed.is_active,
        file: uploaded
            .as_ref()
            .map(|(file_key, file_name, size_bytes)| ReplacementFile {
                file_key,
                file_name,
                size_bytes: *size_bytes,
            }),
    };
    match repo::writer::update_download(&state.pool, id, &patch).await {
        Ok((row, superseded_key)) => {
            if let Some(old_key) = superseded_key {
                delete_or_log(state.storage.as_ref(), &old_key, "replaced download").await;
            }
            Ok((row, uploaded.is_some()))
        }
        Err(err) => {
            if let Some((ref new_key, _, _)) = uploaded {
                delete_or_log(state.storage.as_ref(), new_key, "replaced download").await;
            }
            Err(err)
        }
    }
}

pub(in crate::modules::downloads) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
    input: UpdateDownloadInput,
) -> Result<DownloadAdminDto, AppError> {
    let parsed = parse_update_input(input)?;
    if repo::reader::find_by_id(&state.pool, id).await?.is_none() {
        return Err(AppError::not_found("FILE_NOT_FOUND"));
    }
    if let Some(ref title) = parsed.title
        && repo::reader::title_taken(&state.pool, title, Some(id)).await?
    {
        return Err(AppError::conflict("DUPLICATE_DOWNLOAD_TITLE"));
    }

    let (updated, replaced_file) = save_with_optional_pdf(state, id, parsed).await?;
    let actor_str = actor_id.to_string();
    let res_id = updated.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.download.update",
        "admission_downloads",
        Some(&res_id),
        Some(json!({
            "title": updated.title,
            "isActive": updated.is_active,
            "replacedFile": replaced_file,
        })),
    )
    .await;
    Ok(DownloadAdminDto::from(updated))
}
