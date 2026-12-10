use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::journals::dto::JournalEntryDto;
use crate::modules::journals::repo::reader::find_by_id;
use crate::state::FinanceState;

pub(crate) async fn execute(state: &FinanceState, id: Uuid) -> Result<JournalEntryDto, AppError> {
    find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Entri jurnal tidak ditemukan"))
}
