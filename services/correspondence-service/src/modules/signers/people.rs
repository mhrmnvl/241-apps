use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::signers::domain::CorrespondenceSigner;
use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

struct SignerPerson {
    name: String,
    nip: Option<String>,
}

#[derive(Default)]
pub(crate) struct SignerPeople(HashMap<Uuid, SignerPerson>);

impl SignerPeople {
    pub(crate) async fn load(state: &CorrespondenceState) -> Result<Self, AppError> {
        let signers = repo::list(&state.pool, None).await?;
        let employee_ids: Vec<Uuid> = signers.iter().filter_map(|row| row.employee_id).collect();
        if employee_ids.is_empty() {
            return Ok(Self::default());
        }
        let mut employees = state.employee_lookup.list_employees().await.answered()?;
        employees.retain(|row| employee_ids.contains(&row.id));
        let user_ids: Vec<Uuid> = employees.iter().map(|row| row.user_id).collect();
        let profiles = state
            .identity_lookup
            .find_by_user_ids(&user_ids)
            .await
            .answered()?;
        Ok(Self(
            employees
                .into_iter()
                .filter_map(|row| {
                    let name = profiles.get(&row.user_id)?.name.clone();
                    Some((row.id, SignerPerson { name, nip: row.nip }))
                })
                .collect(),
        ))
    }

    pub(crate) fn apply(&self, mut signer: CorrespondenceSigner) -> CorrespondenceSigner {
        if let Some(person) = signer.employee_id.and_then(|id| self.0.get(&id)) {
            signer.name.clone_from(&person.name);
            signer.nip.clone_from(&person.nip);
        }
        signer
    }
}
