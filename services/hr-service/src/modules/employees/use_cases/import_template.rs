use platform_core::error::AppError;

use super::super::repo;
use crate::shared::excel::writer::build_import_template;
use crate::state::HrState;

pub(crate) async fn execute(state: &HrState) -> Result<Vec<u8>, AppError> {
    let active_types = repo::import_queries::list_active_employment_types(&state.pool).await?;
    let codes: Vec<String> = active_types.into_iter().map(|item| item.code).collect();
    build_import_template(&codes)
}
