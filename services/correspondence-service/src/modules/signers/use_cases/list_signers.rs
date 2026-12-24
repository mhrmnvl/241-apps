use platform_core::error::AppError;

use crate::modules::signers::domain::CorrespondenceSigner;
use crate::modules::signers::people::SignerPeople;
use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    include_inactive: bool,
) -> Result<Vec<CorrespondenceSigner>, AppError> {
    let signers = repo::list(&state.pool, include_inactive).await?;
    let people = SignerPeople::load(state).await?;
    Ok(signers
        .into_iter()
        .map(|signer| people.apply(signer))
        .collect())
}
