use platform_core::error::AppError;

use crate::modules::document_types::dto::DocumentTypeDto;
use crate::modules::document_types::repo;
use crate::state::AdmissionState;

pub(in crate::modules::document_types) async fn execute(
    state: &AdmissionState,
) -> Result<Vec<DocumentTypeDto>, AppError> {
    let rows = repo::reader::find_all(&state.pool).await?;
    Ok(rows.into_iter().map(DocumentTypeDto::from).collect())
}
