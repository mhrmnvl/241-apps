use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::profiles::domain::{
    ProfileWithAvatarResponseDto, UpdateProfileDto, parse_flexible_date, validate_gender,
    validate_marital_status,
};
use crate::modules::profiles::repo::profile_repo::{self, ProfileUpdateValues};
use crate::state::IdentityState;

use super::get_profile;

pub async fn execute(
    state: &IdentityState,
    user_id: Uuid,
    dto: UpdateProfileDto,
) -> Result<ProfileWithAvatarResponseDto, AppError> {
    let current = profile_repo::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Profil akun tidak ditemukan"))?;

    let email = apply_opt_string(dto.email, current.email);
    let phone = apply_opt_string(dto.phone, current.phone);
    let religion_id = apply_opt_uuid(
        &dto.religion_id,
        current.religion.as_ref().map(|r| r.id.as_str()),
    );
    let blood_type_id = apply_opt_uuid(
        &dto.blood_type_id,
        current.blood_type.as_ref().map(|b| b.id.as_str()),
    );
    let marital_status = apply_marital(dto.marital_status, current.marital_status)?;

    let values = ProfileUpdateValues {
        name: dto.name.map_or(current.name, |s| s.trim().to_owned()),
        nik: dto.nik.map_or(current.nik, |s| s.trim().to_owned()),
        gender: match dto.gender.as_deref() {
            Some(g) => validate_gender(g)?.to_owned(),
            None => current.gender,
        },
        birth_place: dto
            .birth_place
            .map_or(current.birth_place, |s| s.trim().to_owned()),
        birth_date: match dto.birth_date.as_deref() {
            Some(raw) => parse_flexible_date(raw)?,
            None => current.birth_date,
        },
        email,
        phone,
        marital_status,
        no_kk: apply_opt_string(dto.no_kk, current.no_kk),
        npwp: apply_opt_string(dto.npwp, current.npwp),
        religion_id,
        blood_type_id,
    };

    assert_unique_and_refs(state, user_id, &values).await?;
    profile_repo::save_profile_update(&state.pool, user_id, &values).await?;
    get_profile::execute(state, user_id).await
}

fn apply_opt_string(field: PatchField<String>, current: Option<String>) -> Option<String> {
    match field.normalize() {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(v) => Some(v),
    }
}

fn apply_opt_uuid(field: &PatchField<Uuid>, current: Option<&str>) -> Option<Uuid> {
    match field {
        PatchField::Unchanged => current.and_then(|s| Uuid::parse_str(s).ok()),
        PatchField::Clear => None,
        PatchField::Set(id) => Some(*id),
    }
}

fn apply_marital(
    field: PatchField<String>,
    current: Option<String>,
) -> Result<Option<String>, AppError> {
    match field.normalize() {
        PatchField::Unchanged => Ok(current),
        PatchField::Clear => Ok(None),
        PatchField::Set(raw) => Ok(Some(validate_marital_status(&raw)?.to_owned())),
    }
}

async fn assert_unique_and_refs(
    state: &IdentityState,
    user_id: Uuid,
    v: &ProfileUpdateValues,
) -> Result<(), AppError> {
    if profile_repo::is_field_taken(&state.pool, "nik", &v.nik, user_id).await? {
        return Err(AppError::conflict("DUPLICATE_NIK", "NIK sudah terdaftar"));
    }
    if let Some(ref email) = v.email
        && profile_repo::is_field_taken(&state.pool, "email", email, user_id).await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_EMAIL",
            "Email sudah terdaftar",
        ));
    }
    if let Some(ref phone) = v.phone
        && profile_repo::is_field_taken(&state.pool, "phone", phone, user_id).await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_PHONE",
            "Nomor telepon sudah terdaftar",
        ));
    }
    if let Some(rel_id) = v.religion_id
        && !profile_repo::reference_exists(&state.pool, "religions", rel_id).await?
    {
        return Err(AppError::bad_request("Agama tidak ditemukan"));
    }
    if let Some(bt_id) = v.blood_type_id
        && !profile_repo::reference_exists(&state.pool, "blood_types", bt_id).await?
    {
        return Err(AppError::bad_request("Golongan darah tidak ditemukan"));
    }
    Ok(())
}
