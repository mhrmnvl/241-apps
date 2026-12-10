use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::downloads::domain::validate_reorder_ids;
use crate::modules::downloads::dto::{DownloadAdminDto, ReorderDownloadsRequest};
use crate::modules::downloads::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::downloads) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    req: ReorderDownloadsRequest,
) -> Result<Vec<DownloadAdminDto>, AppError> {
    let existing: Vec<Uuid> = repo::reader::find_all(&state.pool)
        .await?
        .into_iter()
        .map(|row| row.id)
        .collect();
    validate_reorder_ids(&existing, &req.ids)?;
    repo::writer::reorder_downloads(&state.pool, &req.ids).await?;

    let actor_str = actor_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.download.reorder",
        "admission_downloads",
        None,
        Some(json!({ "ids": req.ids })),
    )
    .await;

    let rows = repo::reader::find_all(&state.pool).await?;
    Ok(rows.into_iter().map(DownloadAdminDto::from).collect())
}
