use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::letters::repo;
use crate::modules::letters::use_cases::detail_mapper::load_and_map_letter_detail;
use crate::modules::letters::use_cases::dto::LetterDetailDto;
use crate::modules::letters::use_cases::signer_people::SignerPeople;
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
) -> Result<LetterDetailDto, AppError> {
    let (school, people) = tokio::try_join!(
        state.profile_lookup.get_school_profile(),
        SignerPeople::load(state),
    )?;
    let issued = repo::issue::issue_letter(&state.pool, id, actor_uuid, &school, &people).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter.issued",
        "counseling_letter",
        issued.id,
        Some(json!({
            "letterType": issued.letter_type,
            "letterYear": issued.letter_year,
            "sequenceNumber": issued.sequence_number,
            "letterNumber": issued.letter_number,
        })),
    )
    .await;
    load_and_map_letter_detail(state, issued, true).await
}
