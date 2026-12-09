use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    BulkImportEmployeeRowDto, BulkImportEmployeeRowResultDto, BulkImportEmployeesResponseDto,
    BulkImportRowStatus, normalize_optional, validate_import_row,
};
use super::super::repo;
use crate::shared::excel::parser::parse_employees_xlsx;
use crate::state::HrState;

#[derive(Default)]
struct SeenKeys {
    identifier: HashMap<String, usize>,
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
    fn find_identifier(&self, raw: &str) -> Option<usize> {
        find_key(&self.identifier, Some(raw)).map(|(_, row)| row)
    }

    fn find_conflict(
        &self,
        dto: &BulkImportEmployeeRowDto,
    ) -> Option<(&'static str, String, usize)> {
        [
            ("NIP", dto.nip.as_deref(), &self.nip),
            ("NUPTK", dto.nuptk.as_deref(), &self.nuptk),
            ("NIK", Some(dto.nik.as_str()), &self.nik),
        ]
        .into_iter()
        .find_map(|(label, raw, map)| {
            let (val, first_row) = find_key(map, raw)?;
            Some((label, val, first_row))
        })
    }

    fn record(&mut self, dto: &BulkImportEmployeeRowDto, row_num: usize) {
        insert_if_absent(&mut self.identifier, Some(&dto.identifier), row_num);
        insert_if_absent(&mut self.nip, dto.nip.as_deref(), row_num);
        insert_if_absent(&mut self.nuptk, dto.nuptk.as_deref(), row_num);
        insert_if_absent(&mut self.nik, Some(&dto.nik), row_num);
    }
}

async fn find_db_conflict(
    state: &HrState,
    dto: &BulkImportEmployeeRowDto,
    nik_owner_id: Option<Uuid>,
) -> Result<Option<(Uuid, String)>, AppError> {
    if let Some(nip) = normalize_optional(dto.nip.as_deref())
        && let Some(id) = repo::import_queries::find_id_by_nip(&state.pool, &nip).await?
    {
        return Ok(Some((id, format!("NIP \"{nip}\""))));
    }
    if let Some(nuptk) = normalize_optional(dto.nuptk.as_deref())
        && let Some(id) = repo::import_queries::find_id_by_nuptk(&state.pool, &nuptk).await?
    {
        return Ok(Some((id, format!("NUPTK \"{nuptk}\""))));
    }
    if let Some(owner_id) = nik_owner_id
        && let Some(id) = repo::import_queries::find_id_by_user_id(&state.pool, owner_id).await?
    {
        return Ok(Some((id, format!("NIK \"{}\"", dto.nik.trim()))));
    }
    Ok(None)
}

async fn evaluate_row(
    state: &HrState,
    et_map: &HashMap<String, Uuid>,
    seen: &mut SeenKeys,
    row_num: usize,
    dto: BulkImportEmployeeRowDto,
) -> Result<BulkImportEmployeeRowResultDto, AppError> {
    let validation_errors = validate_import_row(&dto);
    if !validation_errors.is_empty() {
        let msg = format!("Validation failed: {}", validation_errors.join("; "));
        return Ok(BulkImportEmployeeRowResultDto::failed(row_num, dto, msg));
    }
    let code = dto.employment_type_code.trim();
    if !et_map.contains_key(&code.to_lowercase()) {
        let msg = format!("Employment type with code \"{code}\" not found");
        return Ok(BulkImportEmployeeRowResultDto::failed(row_num, dto, msg));
    }
    if let Some(first_row) = seen.find_identifier(&dto.identifier) {
        let msg = format!(
            "Username \"{}\" is duplicated in this file (row {first_row})",
            dto.identifier
        );
        return Ok(BulkImportEmployeeRowResultDto::failed(row_num, dto, msg));
    }
    if let Some((label, value, first_row)) = seen.find_conflict(&dto) {
        let msg = format!("{label} \"{value}\" is duplicated in this file (row {first_row})");
        return Ok(BulkImportEmployeeRowResultDto::conflict(
            row_num, dto, None, msg,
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
    state: &HrState,
    row_num: usize,
    dto: BulkImportEmployeeRowDto,
) -> Result<BulkImportEmployeeRowResultDto, AppError> {
    let lookup = state
        .account_provisioning
        .lookup(Some(dto.identifier.trim()), Some(dto.nik.trim()))
        .await?;
    if let Some((existing_id, label)) = find_db_conflict(state, &dto, lookup.nik_owner_id).await? {
        let msg = format!("{label} matches existing employee (ID: {existing_id})");
        return Ok(BulkImportEmployeeRowResultDto::conflict(
            row_num,
            dto,
            Some(existing_id),
            msg,
        ));
    }
    if lookup.identifier_taken {
        let msg = format!(
            "Identifier \"{}\" is already registered to another account",
            dto.identifier
        );
        return Ok(BulkImportEmployeeRowResultDto::failed(row_num, dto, msg));
    }
    if lookup.nik_owner_id.is_some() {
        let msg = format!(
            "NIK \"{}\" is already registered to another account",
            dto.nik
        );
        return Ok(BulkImportEmployeeRowResultDto::failed(row_num, dto, msg));
    }
    Ok(BulkImportEmployeeRowResultDto::success(row_num, dto))
}

pub(crate) async fn execute(
    state: &HrState,
    file_bytes: &[u8],
) -> Result<BulkImportEmployeesResponseDto, AppError> {
    let parsed_rows = parse_employees_xlsx(file_bytes)?;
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
