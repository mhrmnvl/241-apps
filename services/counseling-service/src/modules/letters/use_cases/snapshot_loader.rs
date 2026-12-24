use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::letters::domain::{
    LetterSignerSnapshotDto, LetterStatus, LetterheadDto, SignerPosition,
};
use crate::modules::letters::repo::{self, LetterRecord};
use crate::modules::letters::use_cases::signer_people::SignerPeople;
use crate::state::CounselingState;

async fn resolve_live_signer(
    pool: &PgPool,
    signer_id: Option<Uuid>,
    position: SignerPosition,
    people: &SignerPeople,
) -> Option<LetterSignerSnapshotDto> {
    let id = signer_id?;
    let s = repo::signers::find_active_signer_by_id(pool, id)
        .await
        .ok()
        .map(|signer| people.apply(signer))?;
    Some(LetterSignerSnapshotDto {
        position,
        id: s.id,
        name: s.name,
        title: s.title,
        nip: s.nip,
        role_slot: s.role_slot,
        signature_attachment_id: s.signature_attachment_id,
    })
}

pub(super) async fn resolve_letterhead_and_signers(
    state: &CounselingState,
    r: &LetterRecord,
) -> Result<(LetterheadDto, Vec<LetterSignerSnapshotDto>), AppError> {
    if r.status != LetterStatus::Draft
        && let (Some(lh_val), Some(sg_val)) = (&r.letterhead_snapshot, &r.signers_snapshot)
    {
        let lh: LetterheadDto = serde_json::from_value(lh_val.clone())
            .map_err(|e| AppError::internal(format!("invalid letterhead_snapshot: {e}")))?;
        let sg: Vec<LetterSignerSnapshotDto> = serde_json::from_value(sg_val.clone())
            .map_err(|e| AppError::internal(format!("invalid signers_snapshot: {e}")))?;
        return Ok((lh, sg));
    }
    let pool = &state.pool;
    let (settings, school, people) = tokio::join!(
        repo::settings::get_settings(pool),
        state.profile_lookup.get_school_profile(),
        SignerPeople::load(state),
    );
    let (settings, school) = (settings?, school.unwrap_or_default());
    let people = people.unwrap_or_default();
    let letterhead = settings.letterhead(&school);
    let mut signers = Vec::new();
    if let Some(p) =
        resolve_live_signer(pool, r.primary_signer_id, SignerPosition::Primary, &people).await
    {
        signers.push(p);
    }
    if let Some(s) = resolve_live_signer(
        pool,
        r.secondary_signer_id,
        SignerPosition::Secondary,
        &people,
    )
    .await
    {
        signers.push(s);
    }
    Ok((letterhead, signers))
}
