use std::collections::HashMap;

use platform_core::error::{AppError, Refusal};
use tokio::task::spawn_blocking;
use uuid::Uuid;

use super::super::domain::{
    BulkImportEmployeeRowDto, BulkImportEmployeeRowResultDto, BulkImportEmployeesResponseDto,
    BulkImportRowStatus, normalize_optional, validate_import_row,
};
use super::super::repo;
use crate::shared::excel::parser::parse_employees_xlsx;
use crate::state::EmployeeState;

#[derive(Default)]
struct SeenKeys {
    username: HashMap<String, usize>,
    nip: HashMap<String, usize>,
    nuptk: HashMap<String, usize>,
    nik: HashMap<String, usize>,
}

fn find_key(map: &HashMap<String, usize>, raw: Option<&str>) -> Option<(String, usize)> {
    let key = normalize_optional(raw)?;
    let &first_row = map.get(&key)?;
    Some((key, first_row))
}

fn insert_if_absent(map: &mut HashMap<String, usize>, raw: Option<&str>, row_num: usize) {
    if let Some(key) = normalize_optional(raw) {
        map.entry(key).or_insert(row_num);
    }
}

impl SeenKeys {
    fn find_username(&self, raw: &str) -> Option<usize> {
        find_key(&self.username, Some(raw)).map(|(_, row)| row)
    }

    fn find_conflict(
        &self,
        dto: &BulkImportEmployeeRowDto,
    ) -> Option<(&'static str, String, usize)> {
        [
            ("nip", dto.nip.as_deref(), &self.nip),
            ("nuptk", dto.nuptk.as_deref(), &self.nuptk),
            ("nik", Some(dto.nik.as_str()), &self.nik),
        ]
        .into_iter()
        .find_map(|(field, raw, map)| {
            let (val, first_row) = find_key(map, raw)?;
            Some((field, val, first_row))
        })
    }

    fn record(&mut self, dto: &BulkImportEmployeeRowDto, row_num: usize) {
        insert_if_absent(&mut self.username, Some(&dto.username), row_num);
        insert_if_absent(&mut self.nip, dto.nip.as_deref(), row_num);
        insert_if_absent(&mut self.nuptk, dto.nuptk.as_deref(), row_num);
        insert_if_absent(&mut self.nik, Some(&dto.nik), row_num);
    }
}

fn registered_to_other_employee(field: &str, value: &str) -> Refusal {
    Refusal::new("REGISTERED_TO_OTHER_EMPLOYEE")
        .with("field", field)
        .with("value", value.trim())
}

fn duplicate_in_file(field: &str, value: &str, first_row: usize) -> Refusal {
    Refusal::new("DUPLICATE_IN_FILE")
        .with("field", field)
        .with("value", value)
        .with("row", first_row)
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

async fn evaluate_row(
    state: &EmployeeState,
    et_map: &HashMap<String, Uuid>,
    seen: &mut SeenKeys,
    row_num: usize,
    dto: BulkImportEmployeeRowDto,
) -> Result<BulkImportEmployeeRowResultDto, AppError> {
    let issues = validate_import_row(&dto);
    if !issues.is_empty() {
        return Ok(BulkImportEmployeeRowResultDto::failed(row_num, dto, issues));
    }
    let code = dto.employment_type_code.trim();
    if !et_map.contains_key(&code.to_lowercase()) {
        let issue = Refusal::new("EMPLOYMENT_TYPE_CODE_NOT_FOUND")
            .with("field", "employmentTypeCode")
            .with("code", code);
        return Ok(BulkImportEmployeeRowResultDto::failed(
            row_num,
            dto,
            vec![issue],
        ));
    }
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
    let result = evaluate_against_stores(state, row_num, dto).await?;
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
) -> Result<BulkImportEmployeeRowResultDto, AppError> {
    let lookup = state
        .account_provisioning
        .lookup(Some(dto.username.trim()), Some(dto.nik.trim()))
        .await?;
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
    let parsed_rows = spawn_blocking(move || parse_employees_xlsx(&file_bytes))
        .await
        .map_err(|err| AppError::internal(format!("excel parse task failed: {err}")))??;
    let active_types = repo::import_queries::list_active_employment_types(&state.pool).await?;
    let et_map: HashMap<String, Uuid> = active_types
        .into_iter()
        .map(|item| (item.code.trim().to_lowercase(), item.id))
        .collect();
    let mut seen = SeenKeys::default();
    let mut results = Vec::with_capacity(parsed_rows.len());
    for (idx, parsed) in parsed_rows.into_iter().enumerate() {
        let dto = BulkImportEmployeeRowDto::from(parsed);
        let row_result = evaluate_row(state, &et_map, &mut seen, idx + 2, dto).await?;
        results.push(row_result);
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
