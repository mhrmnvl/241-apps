use chrono::Datelike;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::domain::{
    IncomingLetter, UpdateIncomingLetterInput, validate_update_incoming,
};
use crate::modules::incoming::repo;
use crate::modules::incoming::use_cases::write_incoming_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    input: UpdateIncomingLetterInput,
) -> Result<IncomingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let validated = validate_update_incoming(input)?;
    let mut tx = state.pool.begin().await?;
    let existing = repo::lock_by_id_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat masuk tidak ditemukan"))?;
    if let Some(new_received_date) = validated.received_date
        && new_received_date.year() != existing.agenda_year
    {
        return Err(AppError::conflict(
            "INCOMING_YEAR_LOCKED",
            "Tahun tanggal terima tidak dapat diubah karena nomor agenda sudah dikunci per tahun",
        ));
    }
    let mut updated = repo::update_incoming_in_tx(&mut tx, id, actor_id, &validated).await?;
    updated.dispositions = repo::list_by_incoming_id_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    write_incoming_audit(
        state,
        &user.user_id,
        "correspondence-incoming.update",
        updated.id,
        json!({
            "agendaYear": updated.agenda_year,
            "agendaNumber": updated.agenda_number,
        }),
    )
    .await;
    Ok(updated)
}
