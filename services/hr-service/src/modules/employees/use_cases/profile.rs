use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    ProfileResponseDto, UpdateEmployeeProfileInput, validate_update_profile,
};
use super::super::repo;
use crate::state::HrState;

pub(crate) async fn execute(
    state: &HrState,
    id: Uuid,
    input: UpdateEmployeeProfileInput,
) -> Result<ProfileResponseDto, AppError> {
    let validated = validate_update_profile(input)?;
    let user_id = repo::queries::find_user_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pegawai tidak ditemukan"))?;
    if let Some(ref nik) = validated.nik {
        let lookup = state.account_provisioning.lookup(None, Some(nik)).await?;
        if lookup.nik_owner_id.is_some_and(|owner| owner != user_id) {
            return Err(AppError::conflict(
                "EMPLOYEE_NIK_EXISTS",
                "NIK sudah terdaftar",
            ));
        }
    }
    let profile = state
        .account_provisioning
        .update_profile(user_id, validated)
        .await?;
    state.profile_lookup.invalidate(user_id).await;
    Ok(profile)
}
