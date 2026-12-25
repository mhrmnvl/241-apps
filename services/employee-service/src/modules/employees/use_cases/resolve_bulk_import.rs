use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::super::domain::{
    BulkImportEmployeeRowDto, CreateEmployeeInput, ResolveBulkImportAction,
    ResolveBulkImportConflictDto, ResolveBulkImportConflictsDto, ResolveBulkImportErrorDto,
    ResolveBulkImportResponseDto, UpdateEmployeeInput, UpdateEmployeeProfileInput,
    normalize_optional, validate_resolve_request,
};
use super::super::repo;
use crate::clients::account_provisioning::AccountLookupResult;
use crate::state::EmployeeState;

enum ResolvedTarget {
    Existing(Uuid),
    New(AccountLookupResult),
}

async fn resolve_target(
    state: &EmployeeState,
    data: &BulkImportEmployeeRowDto,
) -> Result<ResolvedTarget, AppError> {
    if let Some(nip) = normalize_optional(data.nip.as_deref())
        && let Some(id) = repo::import_queries::find_id_by_nip(&state.pool, &nip).await?
    {
        return Ok(ResolvedTarget::Existing(id));
    }
    if let Some(nuptk) = normalize_optional(data.nuptk.as_deref())
        && let Some(id) = repo::import_queries::find_id_by_nuptk(&state.pool, &nuptk).await?
    {
        return Ok(ResolvedTarget::Existing(id));
    }
    let username = data.username.trim();
    let nik = data.nik.trim();
    let lookup = state
        .account_provisioning
        .lookup(
            (!username.is_empty()).then_some(username),
            (!nik.is_empty()).then_some(nik),
        )
        .await?;
    if let Some(owner_id) = lookup.nik_owner_id
        && let Some(id) = repo::import_queries::find_id_by_user_id(&state.pool, owner_id).await?
    {
        return Ok(ResolvedTarget::Existing(id));
    }
    Ok(ResolvedTarget::New(lookup))
}

async fn create_from_row(
    state: &EmployeeState,
    data: &BulkImportEmployeeRowDto,
    employment_type_id: Uuid,
    lookup: AccountLookupResult,
) -> Result<(), AppError> {
    let input = CreateEmployeeInput {
        username: Some(data.username.trim().to_owned()),
        password: Some(data.password.clone()),
        name: data.name.trim().to_owned(),
        nik: data.nik.trim().to_owned(),
        gender: data.gender.trim().to_owned(),
        birth_place: data.birth_place.trim().to_owned(),
        birth_date: data.birth_date.trim().to_owned(),
        email: normalize_optional(data.email.as_deref()),
        phone: normalize_optional(data.phone.as_deref()),
        nip: normalize_optional(data.nip.as_deref()),
        nuptk: normalize_optional(data.nuptk.as_deref()),
        employment_type_id,
        position_id: None,
    };
    super::create::execute_with_lookup(state, input, lookup).await?;
    Ok(())
}

async fn update_from_row(
    state: &EmployeeState,
    existing_id: Uuid,
    data: &BulkImportEmployeeRowDto,
    employment_type_id: Uuid,
) -> Result<(), AppError> {
    let emp_input = UpdateEmployeeInput {
        nip: normalize_optional(data.nip.as_deref()).map_or(PatchField::Unchanged, PatchField::Set),
        nuptk: normalize_optional(data.nuptk.as_deref())
            .map_or(PatchField::Unchanged, PatchField::Set),
        employment_type_id: Some(employment_type_id),
    };
    let validated_emp = super::update::validate_and_check(state, existing_id, emp_input).await?;
    let profile_input = UpdateEmployeeProfileInput {
        name: Some(data.name.trim().to_owned()),
        nik: Some(data.nik.trim().to_owned()),
        gender: Some(data.gender.trim().to_owned()),
        birth_place: Some(data.birth_place.trim().to_owned()),
        birth_date: Some(data.birth_date.trim().to_owned()),
        email: normalize_optional(data.email.as_deref()),
        phone: normalize_optional(data.phone.as_deref()),
    };
    super::profile::execute(state, existing_id, profile_input).await?;
    super::update::apply_without_enrich(state, existing_id, &validated_emp).await?;
    Ok(())
}

async fn apply_update_item(
    state: &EmployeeState,
    et_map: &HashMap<String, Uuid>,
    item: &ResolveBulkImportConflictDto,
) -> Result<(), AppError> {
    let code = item.data.employment_type_code.trim();
    let Some(&employment_type_id) = et_map.get(&code.to_lowercase()) else {
        return Err(AppError::not_found("EMPLOYMENT_TYPE_CODE_NOT_FOUND").with("code", code));
    };
    if let Some(id) = item.existing_id {
        return update_from_row(state, id, &item.data, employment_type_id).await;
    }
    match resolve_target(state, &item.data).await? {
        ResolvedTarget::New(lookup) => {
            create_from_row(state, &item.data, employment_type_id, lookup).await
        }
        ResolvedTarget::Existing(id) => {
            update_from_row(state, id, &item.data, employment_type_id).await
        }
    }
}

pub(crate) async fn execute(
    state: &EmployeeState,
    input: ResolveBulkImportConflictsDto,
) -> Result<ResolveBulkImportResponseDto, AppError> {
    validate_resolve_request(&input)?;
    let active_types = repo::import_queries::list_active_employment_types(&state.pool).await?;
    let et_map: HashMap<String, Uuid> = active_types
        .into_iter()
        .map(|item| (item.code.trim().to_lowercase(), item.id))
        .collect();
    let total = input.conflicts.len();
    let mut updated = 0;
    let mut skipped = 0;
    let mut failed = 0;
    let mut errors = Vec::new();
    for (index, item) in input.conflicts.iter().enumerate() {
        if item.action == ResolveBulkImportAction::Skip {
            skipped += 1;
            continue;
        }
        match apply_update_item(state, &et_map, item).await {
            Ok(()) => updated += 1,
            Err(err @ (AppError::ServiceUnavailable { .. } | AppError::Internal { .. })) => {
                return Err(err);
            }
            Err(err) => {
                failed += 1;
                let existing_id = item
                    .existing_id
                    .map_or_else(|| "NEW_ROW".to_owned(), |id| id.to_string());
                tracing::warn!(
                    existing_id = %existing_id,
                    error = %err,
                    "failed to resolve employee bulk import row"
                );
                errors.push(ResolveBulkImportErrorDto {
                    index,
                    existing_id,
                    error: err.into_refusal(),
                });
            }
        }
    }
    Ok(ResolveBulkImportResponseDto {
        total,
        updated,
        skipped,
        failed,
        errors,
    })
}
