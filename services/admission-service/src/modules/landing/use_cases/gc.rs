use std::collections::HashSet;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::landing::domain::{LandingImageRow, LandingSectionRecord, find_unused_images};
use crate::modules::landing::repo;
use crate::state::AdmissionState;

async fn load_gc_inputs(
    state: &AdmissionState,
) -> Result<(Vec<LandingSectionRecord>, Vec<LandingImageRow>), AppError> {
    let sections = repo::sections::find_all_sections(&state.pool).await?;
    let images = repo::images::find_all_images(&state.pool).await?;
    Ok((sections, images))
}

async fn delete_storage_objects(
    state: &AdmissionState,
    images: &[LandingImageRow],
    unused_ids: &[Uuid],
) -> Vec<Uuid> {
    let unused_set: HashSet<Uuid> = unused_ids.iter().copied().collect();
    let mut deleted_ids = Vec::new();
    for image in images.iter().filter(|img| unused_set.contains(&img.id)) {
        match state.storage.delete(&image.file_key).await {
            Ok(()) => deleted_ids.push(image.id),
            Err(err) => tracing::warn!(
                file_key = %image.file_key,
                error = %err,
                "failed to remove unused landing image from storage"
            ),
        }
    }
    deleted_ids
}

async fn prune_unused(state: &AdmissionState, now: DateTime<Utc>) -> Result<(), AppError> {
    let (sections, images) = load_gc_inputs(state).await?;
    let docs: Vec<&Value> = sections
        .iter()
        .flat_map(|s| s.published.iter().chain(s.draft.iter()))
        .collect();
    let unused_ids = find_unused_images(&images, &docs, now);
    if unused_ids.is_empty() {
        return Ok(());
    }
    let deleted_ids = delete_storage_objects(state, &images, &unused_ids).await;
    repo::images::delete_images(&state.pool, &deleted_ids).await
}

pub(super) async fn run_unused_image_gc(state: &AdmissionState, now: DateTime<Utc>) {
    if let Err(err) = prune_unused(state, now).await {
        tracing::warn!(error = %err, "landing image gc failed");
    }
}
