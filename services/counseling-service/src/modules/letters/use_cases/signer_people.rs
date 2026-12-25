use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::letters::repo::{self, LetterSignerRecord};
use crate::state::CounselingState;

struct SignerPerson {
    name: String,
    nip: Option<String>,
}

#[derive(Default)]
pub(in crate::modules::letters) struct SignerPeople(HashMap<Uuid, SignerPerson>);

impl SignerPeople {
    pub(in crate::modules::letters) async fn load(
        state: &CounselingState,
    ) -> Result<Self, AppError> {
        let employee_ids = repo::signers::list_employee_ids(&state.pool).await?;
        if employee_ids.is_empty() {
            return Ok(Self::default());
        }
        let mut employees = state.employee_lookup.list_directory().await?;
        employees.retain(|row| employee_ids.contains(&row.id));
        let user_ids: Vec<Uuid> = employees.iter().map(|row| row.user_id).collect();
        let names = state.profile_lookup.resolve_names(&user_ids).await?;
        Ok(Self(
            employees
                .into_iter()
                .filter_map(|row| {
                    let name = names.get(&row.user_id)?.clone();
                    Some((row.id, SignerPerson { name, nip: row.nip }))
                })
                .collect(),
        ))
    }

    pub(in crate::modules::letters) fn apply(
        &self,
        mut signer: LetterSignerRecord,
    ) -> LetterSignerRecord {
        if let Some(person) = signer.employee_id.and_then(|id| self.0.get(&id)) {
            signer.name.clone_from(&person.name);
            signer.nip.clone_from(&person.nip);
        }
        signer
    }
}
