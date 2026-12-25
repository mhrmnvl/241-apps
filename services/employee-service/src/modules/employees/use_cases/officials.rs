use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::OfficialDto;
use super::super::repo::officials;
use crate::modules::positions::domain::OfficialCode;
use crate::state::EmployeeState;

pub(in crate::modules::employees) async fn execute(
    state: &EmployeeState,
    codes: &str,
) -> Result<Vec<OfficialDto>, AppError> {
    let codes = codes
        .split(',')
        .map(|code| OfficialCode::parse(code.trim()))
        .collect::<Result<Vec<_>, _>>()?;
    let holders = officials::list_holders(&state.pool, &codes).await?;
    let user_ids: Vec<Uuid> = holders.iter().map(|row| row.user_id).collect();
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    Ok(holders
        .into_iter()
        .filter_map(|row| {
            let profile = profiles.get(&row.user_id).filter(|user| user.is_active)?;
            Some(OfficialDto {
                code: row.code,
                employee_id: row.employee_id,
                name: profile.name.clone(),
                title: row.title,
                nip: row.nip,
            })
        })
        .collect())
}
