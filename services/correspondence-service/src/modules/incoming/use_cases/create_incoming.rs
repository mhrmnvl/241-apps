use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;

use crate::modules::incoming::domain::{
    CreateIncomingLetterInput, IncomingLetter, validate_create_incoming,
};
use crate::modules::incoming::repo;
use crate::modules::incoming::use_cases::write_incoming_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    input: CreateIncomingLetterInput,
) -> Result<IncomingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let validated = validate_create_incoming(input, &state.tz)?;
    let mut tx = state.pool.begin().await?;
    let agenda_number = repo::allocate_agenda_number_in_tx(&mut tx, validated.agenda_year).await?;
    let created = repo::insert_incoming_in_tx(&mut tx, agenda_number, actor_id, &validated).await?;
    tx.commit().await?;
    write_incoming_audit(
        state,
        &user.user_id,
        "correspondence-incoming.create",
        created.id,
        json!({
            "agendaYear": created.agenda_year,
            "agendaNumber": created.agenda_number,
            "originLetterNumber": created.origin_letter_number,
        }),
    )
    .await;
    Ok(created)
}
