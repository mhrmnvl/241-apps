use service_kit::error::AppError;
use service_kit::time::today_jakarta;
use uuid::Uuid;

use super::super::domain::{
    CreateEmployeeInput, EmployeeDto, EmployeeRecord, ValidatedCreateEmployee, attach_profile,
    validate_create,
};
use super::super::repo;
use super::super::repo::commands::InsertEmployeeParams;
use crate::clients::account_provisioning::{
    AccountLookupResult, EMPLOYEE_ROLE_CODE, ProvisionAccountInput, ProvisionAccountProfileInput,
};
use crate::state::EmployeeState;
use service_kit::profiles::FullProfile;

async fn pre_check_references(
    state: &EmployeeState,
    v: &ValidatedCreateEmployee,
) -> Result<(), AppError> {
    if !repo::queries::employment_type_exists(&state.pool, v.employment_type_id).await? {
        return Err(AppError::not_found("EMPLOYMENT_TYPE_NOT_FOUND"));
    }
    if let Some(pos_id) = v.position_id {
        match repo::queries::find_position_active(&state.pool, pos_id).await? {
            None => return Err(AppError::not_found("POSITION_NOT_FOUND")),
            Some(false) => {
                return Err(AppError::bad_request("POSITION_INACTIVE"));
            }
            Some(true) => {}
        }
    }
    Ok(())
}

async fn pre_check_local_uniqueness(
    state: &EmployeeState,
    v: &ValidatedCreateEmployee,
) -> Result<(), AppError> {
    if let Some(ref nip) = v.nip
        && repo::queries::nip_exists(&state.pool, nip, None).await?
    {
        return Err(AppError::conflict("EMPLOYEE_NIP_EXISTS"));
    }
    if let Some(ref nuptk) = v.nuptk
        && repo::queries::nuptk_exists(&state.pool, nuptk, None).await?
    {
        return Err(AppError::conflict("EMPLOYEE_NUPTK_EXISTS"));
    }
    Ok(())
}

fn check_account_lookup(lookup: &AccountLookupResult) -> Result<(), AppError> {
    if lookup.username_taken {
        return Err(AppError::conflict("EMPLOYEE_USERNAME_EXISTS"));
    }
    if lookup.nik_owner_id.is_some() {
        return Err(AppError::conflict("EMPLOYEE_NIK_EXISTS"));
    }
    Ok(())
}

fn build_provision_input(
    v: &ValidatedCreateEmployee,
    password_hash: String,
) -> ProvisionAccountInput {
    ProvisionAccountInput {
        username: v.username.clone(),
        password_hash,
        role_code: EMPLOYEE_ROLE_CODE.to_owned(),
        profile: ProvisionAccountProfileInput {
            name: v.name.clone(),
            nik: v.nik.clone(),
            gender: v.gender.clone(),
            birth_place: v.birth_place.clone(),
            birth_date: v.birth_date,
            email: v.email.clone(),
            phone: v.phone.clone(),
        },
    }
}

async fn compensate_account(state: &EmployeeState, user_id: Uuid) {
    if let Err(err) = state.account_provisioning.take_back(user_id).await {
        tracing::error!(
            user_id = %user_id,
            error = %err,
            "failed to take back provisioned account"
        );
        if let Err(err) = state.account_provisioning.deprovision(user_id).await {
            tracing::error!(
                user_id = %user_id,
                error = %err,
                "failed to compensate provisioned account"
            );
        }
    }
}

async fn insert_or_compensate(
    state: &EmployeeState,
    user_id: Uuid,
    v: &ValidatedCreateEmployee,
) -> Result<EmployeeRecord, AppError> {
    let params = InsertEmployeeParams {
        user_id,
        nip: v.nip.as_deref(),
        nuptk: v.nuptk.as_deref(),
        employment_type_id: v.employment_type_id,
        position_id: v.position_id,
        hire_date: today_jakarta(&state.tz),
    };
    match repo::commands::insert_with_optional_position(&state.pool, params).await {
        Ok(rec) => Ok(rec),
        Err(err) => {
            compensate_account(state, user_id).await;
            Err(err)
        }
    }
}

async fn execute_validated(
    state: &EmployeeState,
    v: ValidatedCreateEmployee,
    lookup: Option<AccountLookupResult>,
) -> Result<EmployeeDto, AppError> {
    pre_check_references(state, &v).await?;
    pre_check_local_uniqueness(state, &v).await?;
    let lookup = match lookup {
        Some(existing) => existing,
        None => {
            state
                .account_provisioning
                .lookup(Some(&v.username), Some(&v.nik))
                .await?
        }
    };
    check_account_lookup(&lookup)?;
    let password_hash = state.password_hasher.hash(&v.password).await?;
    let user_id = state
        .account_provisioning
        .provision(build_provision_input(&v, password_hash))
        .await?;
    let record = insert_or_compensate(state, user_id, &v).await?;
    let profile = FullProfile {
        avatar_storage_key: None,
        religion_name: None,
        user_id,
        username: v.username,
        is_active: true,
        name: v.name,
        nik: v.nik,
        gender: v.gender,
        birth_place: v.birth_place,
        birth_date: v.birth_date,
        email: v.email,
        phone: v.phone,
    };
    Ok(attach_profile(record, Some(profile)))
}

pub(crate) async fn execute(
    state: &EmployeeState,
    input: CreateEmployeeInput,
) -> Result<EmployeeDto, AppError> {
    let v = validate_create(input)?;
    execute_validated(state, v, None).await
}

pub(crate) async fn execute_with_lookup(
    state: &EmployeeState,
    input: CreateEmployeeInput,
    lookup: AccountLookupResult,
) -> Result<EmployeeDto, AppError> {
    let v = validate_create(input)?;
    execute_validated(state, v, Some(lookup)).await
}
