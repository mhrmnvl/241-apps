use std::collections::HashMap;

use platform_core::error::{AppError, Refusal};
use tokio::task::spawn_blocking;
use uuid::Uuid;

use super::super::domain::{
    BulkImportEmployeeRowDto, BulkImportEmployeeRowResultDto, BulkImportEmployeesResponseDto,
    BulkImportRowStatus, normalize_optional, validate_import_row,
};
use super::super::repo;
use super::import_duplicates::{SeenKeys, duplicate_in_file};
use crate::clients::account_provisioning::{AccountLookupInput, AccountLookupResult};
use crate::shared::excel::parser::parse_employees_xlsx;
use crate::state::EmployeeState;

fn registered_to_other_employee(field: &str, value: &str) -> Refusal {
    Refusal::new("REGISTERED_TO_OTHER_EMPLOYEE")
        .with("field", field)
        .with("value", value.trim())
}

async fn find_db_conflict(
    state: &EmployeeState,
    dto: &BulkImportEmployeeRowDto,
    nik_owner_id: Option<Uuid>,
) -> Result<Option<(Uuid, Refusal)>, AppError> {
    if let Some(nip) = normalize_optional(dto.nip.as_deref())
        && let Some(id) = repo::import_queries::find_id_by_nip(&state.pool, &nip).await?
    {
        return Ok(Some((id, registered_to_other_employee("nip", &nip))));
    }
    if let Some(nuptk) = normalize_optional(dto.nuptk.as_deref())
        && let Some(id) = repo::import_queries::find_id_by_nuptk(&state.pool, &nuptk).await?
    {
        return Ok(Some((id, registered_to_other_employee("nuptk", &nuptk))));
    }
    if let Some(owner_id) = nik_owner_id
        && let Some(id) = repo::import_queries::find_id_by_user_id(&state.pool, owner_id).await?
    {
        return Ok(Some((id, registered_to_other_employee("nik", &dto.nik))));
    }
    Ok(None)
}

fn find_row_issues(dto: &BulkImportEmployeeRowDto, et_map: &HashMap<String, Uuid>) -> Vec<Refusal> {
    let mut issues = validate_import_row(dto);
    let code = dto.employment_type_code.trim();
    if issues.is_empty() && !et_map.contains_key(&code.to_lowercase()) {
        issues.push(
            Refusal::new("EMPLOYMENT_TYPE_CODE_NOT_FOUND")
                .with("field", "employmentTypeCode")
                .with("code", code),
        );
    }
    issues
}

async fn evaluate_row(
    state: &EmployeeState,
    seen: &mut SeenKeys,
    row_num: usize,
    dto: BulkImportEmployeeRowDto,
    account: &AccountLookupResult,
) -> Result<BulkImportEmployeeRowResultDto, AppError> {
    if let Some(first_row) = seen.find_username(&dto.username) {
        let issue = duplicate_in_file("username", &dto.username, first_row);
        return Ok(BulkImportEmployeeRowResultDto::failed(
            row_num,
            dto,
            vec![issue],
        ));
    }
    if let Some((field, value, first_row)) = seen.find_conflict(&dto) {
        let issue = duplicate_in_file(field, &value, first_row);
        return Ok(BulkImportEmployeeRowResultDto::conflict(
            row_num, dto, None, issue,
        ));
    }
    let result = evaluate_against_stores(state, row_num, dto, account).await?;
    if result.status != BulkImportRowStatus::Failed
        && let Some(ref accepted) = result.data
    {
        seen.record(accepted, row_num);
    }
    Ok(result)
}

async fn evaluate_against_stores(
    state: &EmployeeState,
    row_num: usize,
    dto: BulkImportEmployeeRowDto,
    lookup: &AccountLookupResult,
) -> Result<BulkImportEmployeeRowResultDto, AppError> {
    if let Some((existing_id, issue)) = find_db_conflict(state, &dto, lookup.nik_owner_id).await? {
        return Ok(BulkImportEmployeeRowResultDto::conflict(
            row_num,
            dto,
            Some(existing_id),
            issue,
        ));
    }
    let taken = if lookup.username_taken {
        Some(("username", &dto.username))
    } else {
        lookup.nik_owner_id.map(|_| ("nik", &dto.nik))
    };
    if let Some((field, value)) = taken {
        let issue = Refusal::new("REGISTERED_TO_OTHER_ACCOUNT")
            .with("field", field)
            .with("value", value.trim());
        return Ok(BulkImportEmployeeRowResultDto::failed(
            row_num,
            dto,
            vec![issue],
        ));
    }
    Ok(BulkImportEmployeeRowResultDto::success(row_num, dto))
}

pub(crate) async fn execute(
    state: &EmployeeState,
    file_bytes: Vec<u8>,
) -> Result<BulkImportEmployeesResponseDto, AppError> {
    let rows = spawn_blocking(move || parse_employees_xlsx(&file_bytes))
        .await
        .map_err(|err| AppError::internal(format!("excel parse task failed: {err}")))??;
    let active_types = repo::import_queries::list_active_employment_types(&state.pool).await?;
    let et_map: HashMap<String, Uuid> = active_types
        .into_iter()
        .map(|item| (item.code.trim().to_lowercase(), item.id))
        .collect();
    let checked: Vec<(BulkImportEmployeeRowDto, Vec<Refusal>)> = rows
        .into_iter()
        .map(|row| {
            let dto = BulkImportEmployeeRowDto::from(row);
            let issues = find_row_issues(&dto, &et_map);
            (dto, issues)
        })
        .collect();
    let asked: Vec<AccountLookupInput> = checked
        .iter()
        .filter(|(_, issues)| issues.is_empty())
        .map(|(row, _)| AccountLookupInput {
            username: row.username.trim().to_owned(),
            nik: row.nik.trim().to_owned(),
        })
        .collect();
    let answers = state.account_provisioning.lookup_many(&asked).await?;
    let mut accounts = answers.iter();
    let mut seen = SeenKeys::default();
    let mut results = Vec::with_capacity(checked.len());
    for (idx, (dto, issues)) in checked.into_iter().enumerate() {
        let account = if issues.is_empty() {
            accounts.next()
        } else {
            None
        };
        results.push(match account {
            Some(account) => evaluate_row(state, &mut seen, idx + 2, dto, account).await?,
            None => BulkImportEmployeeRowResultDto::failed(idx + 2, dto, issues),
        });
    }
    let count_status = |s| results.iter().filter(|r| r.status == s).count();
    Ok(BulkImportEmployeesResponseDto {
        total: results.len(),
        success: count_status(BulkImportRowStatus::Success),
        failed: count_status(BulkImportRowStatus::Failed),
        conflict: count_status(BulkImportRowStatus::Conflict),
        results,
    })
}
