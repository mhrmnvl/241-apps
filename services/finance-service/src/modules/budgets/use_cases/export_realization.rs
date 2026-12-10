use platform_core::error::AppError;
use uuid::Uuid;

use super::realization::load_report;
use crate::modules::budgets::excel::{build_realization_workbook, realization_export_filename};
use crate::state::FinanceState;

pub(crate) struct ExportRealizationResult {
    pub bytes: Vec<u8>,
    pub filename: String,
}

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<ExportRealizationResult, AppError> {
    let report = load_report(&state.pool, id).await?;
    let profile = match state.identity_lookup.get_school_profile().await {
        Ok(profile) => profile,
        Err(err) => {
            tracing::warn!(error = %err, "school profile lookup failed for budget export; using default header");
            None
        }
    };
    let bytes = build_realization_workbook(&report, profile.as_ref())?;
    let filename = realization_export_filename(&report.plan);
    Ok(ExportRealizationResult { bytes, filename })
}
