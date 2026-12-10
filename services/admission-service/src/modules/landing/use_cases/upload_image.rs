use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::landing::domain::{LandingImagePurpose, image_storage_key};
use crate::modules::landing::dto::LandingImageDto;
use crate::modules::landing::repo;
use crate::modules::landing::repo::images::CreateLandingImageRecord;
use crate::shared::upload::{UploadedFile, validate_landing_image};
use crate::state::AdmissionState;

pub(in crate::modules::landing) struct UploadLandingImageInput {
    pub purpose: String,
    pub file: Option<(String, Vec<u8>)>,
}

struct ParsedImageUpload {
    file: UploadedFile,
    width: i32,
    height: i32,
    size_bytes: i32,
}

fn parse_image_upload(input: UploadLandingImageInput) -> Result<ParsedImageUpload, AppError> {
    let _purpose = LandingImagePurpose::parse(&input.purpose)?;
    let (raw_name, raw_bytes) = input.file.ok_or_else(|| {
        AppError::bad_request("Berkas harus gambar JPG, PNG, atau WebP dan maksimal 5 MB")
    })?;
    let file = validate_landing_image(&raw_name, raw_bytes)?;
    let dims = file
        .dimensions
        .ok_or_else(|| AppError::bad_request("Dimensi gambar tidak terbaca"))?;
    let width = i32::try_from(dims.width)
        .map_err(|_| AppError::bad_request("Lebar gambar melebihi batas"))?;
    let height = i32::try_from(dims.height)
        .map_err(|_| AppError::bad_request("Tinggi gambar melebihi batas"))?;
    let size_bytes = i32::try_from(file.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran gambar melebihi batas"))?;
    Ok(ParsedImageUpload {
        file,
        width,
        height,
        size_bytes,
    })
}

pub(in crate::modules::landing) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    input: UploadLandingImageInput,
) -> Result<LandingImageDto, AppError> {
    let parsed = parse_image_upload(input)?;
    let file_key = image_storage_key(Uuid::new_v4(), parsed.file.extension);
    state
        .storage
        .put(&file_key, parsed.file.bytes, parsed.file.mime_type)
        .await?;

    let saved = match repo::images::create_image(
        &state.pool,
        &CreateLandingImageRecord {
            file_key: &file_key,
            mime_type: parsed.file.mime_type,
            width: parsed.width,
            height: parsed.height,
            size_bytes: parsed.size_bytes,
            created_by_id: actor_id,
        },
    )
    .await
    {
        Ok(row) => row,
        Err(err) => {
            if let Err(del_err) = state.storage.delete(&file_key).await {
                tracing::warn!(
                    file_key = %file_key,
                    error = %del_err,
                    "failed to remove landing image after DB error"
                );
            }
            return Err(err);
        }
    };

    Ok(LandingImageDto::from(saved))
}
