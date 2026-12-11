use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::best_effort_delete;
use crate::modules::downloads::domain::{
    DownloadRow, clean_description, download_storage_key, parse_is_active, validate_title,
};
use crate::modules::downloads::dto::DownloadAdminDto;
use crate::modules::downloads::repo;
use crate::modules::downloads::repo::writer::CreateDownloadRecord;
use crate::shared::audit::record_audit;
use crate::shared::upload::{UploadedFile, validate_pdf_upload};
use crate::state::AdmissionState;

pub(in crate::modules::downloads) struct CreateDownloadInput {
    pub title: String,
    pub description: Option<String>,
    pub is_active: Option<String>,
    pub file: Option<(String, Vec<u8>)>,
}

struct ParsedCreate {
    title: String,
    description: Option<String>,
    is_active: bool,
    pdf: UploadedFile,
    size_bytes: i32,
}

fn parse_create_input(input: CreateDownloadInput) -> Result<ParsedCreate, AppError> {
    let title = validate_title(&input.title)?;
    let description = match input.description.as_deref() {
        Some(raw) => clean_description(raw)?,
        None => None,
    };
    let is_active = match input.is_active.as_deref() {
        Some(raw) => parse_is_active(raw)?.unwrap_or(true),
        None => true,
    };
    let (raw_name, raw_bytes) = input
        .file
        .ok_or_else(|| AppError::bad_request("Berkas harus PDF dan maksimal 5 MB"))?;
    let pdf = validate_pdf_upload(&raw_name, raw_bytes)?;
    let size_bytes = i32::try_from(pdf.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran berkas melebihi batas"))?;
    Ok(ParsedCreate {
        title,
        description,
        is_active,
        pdf,
        size_bytes,
    })
}

async fn upload_and_insert(
    state: &AdmissionState,
    parsed: ParsedCreate,
    sort_order: i32,
) -> Result<DownloadRow, AppError> {
    let file_key = download_storage_key(Uuid::new_v4());
    state
        .storage
        .put(&file_key, parsed.pdf.bytes, parsed.pdf.mime_type)
        .await?;
    let record = CreateDownloadRecord {
        title: &parsed.title,
        description: parsed.description.as_deref(),
        file_key: &file_key,
        file_name: &parsed.pdf.original_name,
        size_bytes: parsed.size_bytes,
        sort_order,
        is_active: parsed.is_active,
    };
    match repo::writer::create_download(&state.pool, &record).await {
        Ok(row) => Ok(row),
        Err(err) => {
            best_effort_delete(state, &file_key).await;
            Err(err)
        }
    }
}

pub(in crate::modules::downloads) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    input: CreateDownloadInput,
) -> Result<DownloadAdminDto, AppError> {
    let parsed = parse_create_input(input)?;
    if repo::reader::title_taken(&state.pool, &parsed.title, None).await? {
        return Err(AppError::conflict(
            "DUPLICATE_DOWNLOAD_TITLE",
            "Judul berkas sudah ada",
        ));
    }

    let sort_order = repo::reader::max_sort_order(&state.pool).await? + 1;
    let created = upload_and_insert(state, parsed, sort_order).await?;

    let actor_str = actor_id.to_string();
    let res_id = created.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.download.create",
        "admission_downloads",
        Some(&res_id),
        Some(json!({
            "title": created.title,
            "fileName": created.file_name,
            "sizeBytes": created.size_bytes,
            "isActive": created.is_active,
        })),
    )
    .await;

    Ok(DownloadAdminDto::from(created))
}
