use std::collections::{BTreeSet, HashMap};

use platform_core::error::{AppError, Refusal};
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::modules::students::domain::bulk_import_validation::validate_import_row;
use crate::modules::students::http::import_export_dto::{
    BulkImportRowResultDto, BulkImportRowStatus, BulkImportStudentRowDto,
    BulkImportStudentsResponseDto,
};
use crate::modules::students::repo::queries;
use crate::modules::students::use_cases::academic_refs::{AcademicRefs, load_academic_refs};
use crate::modules::students::use_cases::import_accounts::fail_taken_accounts;
use crate::shared::excel::parser::parse_students_xlsx;
use crate::state::StudentState;

struct ExistingStudentLookup {
    by_nis: HashMap<String, Uuid>,
    by_nisn: HashMap<String, Uuid>,
}

pub(crate) async fn execute(
    state: &StudentState,
    bytes: Vec<u8>,
) -> Result<BulkImportStudentsResponseDto, AppError> {
    let parsed = spawn_blocking(move || parse_students_xlsx(&bytes))
        .await
        .map_err(|err| AppError::internal(format!("excel parse task failed: {err}")))??;
    let dtos: Vec<BulkImportStudentRowDto> = parsed
        .into_iter()
        .map(BulkImportStudentRowDto::from)
        .collect();
    let refs = load_academic_refs(state, dtos.iter()).await?;
    let existing = load_existing_students(state, &dtos).await?;

    let mut seen = HashMap::new();
    let mut results: Vec<BulkImportRowResultDto> = dtos
        .into_iter()
        .enumerate()
        .map(|(idx, dto)| evaluate_row(idx + 2, dto, &refs, &existing, &mut seen))
        .collect();
    fail_taken_accounts(state, &mut results).await?;

    Ok(BulkImportStudentsResponseDto {
        total: results.len(),
        success: count_status(&results, BulkImportRowStatus::Success),
        failed: count_status(&results, BulkImportRowStatus::Failed),
        conflict: count_status(&results, BulkImportRowStatus::Conflict),
        results,
    })
}

fn count_status(results: &[BulkImportRowResultDto], target: BulkImportRowStatus) -> usize {
    results.iter().filter(|r| r.status == target).count()
}

fn unique_non_empty<'a>(values: impl Iterator<Item = &'a str>) -> Vec<String> {
    values
        .filter(|s| !s.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(str::to_owned)
        .collect()
}

async fn load_existing_students(
    state: &StudentState,
    dtos: &[BulkImportStudentRowDto],
) -> Result<ExistingStudentLookup, AppError> {
    let nis_codes = unique_non_empty(dtos.iter().map(|d| d.nis.as_str()));
    let nisn_values = unique_non_empty(dtos.iter().map(|d| d.nisn.as_str()));
    let rows =
        queries::find_existing_ids_by_nis_or_nisn(&state.pool, &nis_codes, &nisn_values).await?;
    let mut by_nis = HashMap::with_capacity(rows.len());
    let mut by_nisn = HashMap::with_capacity(rows.len());
    for row in rows {
        if !row.nis.is_empty() {
            by_nis.entry(row.nis).or_insert(row.id);
        }
        if !row.nisn.is_empty() {
            by_nisn.entry(row.nisn).or_insert(row.id);
        }
    }
    Ok(ExistingStudentLookup { by_nis, by_nisn })
}

fn evaluate_row(
    row: usize,
    dto: BulkImportStudentRowDto,
    refs: &AcademicRefs,
    existing_lookup: &ExistingStudentLookup,
    seen: &mut HashMap<String, usize>,
) -> BulkImportRowResultDto {
    let duplicate = track_file_duplicate(
        [("nis", dto.nis.clone()), ("nisn", dto.nisn.clone())],
        row,
        seen,
    );
    let account = [
        ("username", dto.username.trim().to_lowercase()),
        ("nik", dto.nik.trim().to_owned()),
    ];
    let same_account = track_file_duplicate(account, row, seen);
    let dup_nis = existing_lookup.by_nis.get(&dto.nis).copied();
    let dup_nisn = existing_lookup.by_nisn.get(&dto.nisn).copied();
    let existing = dup_nis.or(dup_nisn);
    let registered = existing.map(|_| already_registered(&dto, dup_nis.is_some()));
    let mut issues = validate_import_row(&dto);

    if !issues.is_empty() {
        issues.extend(registered);
        return build_result(row, BulkImportRowStatus::Failed, issues, existing, dto);
    }
    if let Some(issue) = missing_academic_ref(&dto, refs) {
        return build_result(row, BulkImportRowStatus::Failed, vec![issue], None, dto);
    }
    if let Some(issue) = registered.or(duplicate) {
        return build_result(
            row,
            BulkImportRowStatus::Conflict,
            vec![issue],
            existing,
            dto,
        );
    }
    if let Some(issue) = same_account {
        return build_result(row, BulkImportRowStatus::Failed, vec![issue], None, dto);
    }
    build_result(row, BulkImportRowStatus::Success, Vec::new(), None, dto)
}

fn track_file_duplicate(
    fields: [(&str, String); 2],
    row_number: usize,
    seen: &mut HashMap<String, usize>,
) -> Option<Refusal> {
    let mut duplicate = None;
    for (field, value) in fields {
        if value.is_empty() {
            continue;
        }
        let key = format!("{field}:{value}");
        if let Some(&first_row) = seen.get(&key) {
            duplicate.get_or_insert_with(|| {
                Refusal::new("DUPLICATE_IN_FILE")
                    .with("field", field)
                    .with("value", value)
                    .with("row", first_row)
            });
        } else {
            seen.insert(key, row_number);
        }
    }
    duplicate
}

fn missing_academic_ref(dto: &BulkImportStudentRowDto, refs: &AcademicRefs) -> Option<Refusal> {
    if let Some(level) = dto.grade
        && !refs.grades.contains_key(&level)
    {
        return Some(
            Refusal::new("GRADE_LEVEL_NOT_FOUND")
                .with("field", "grade")
                .with("level", level),
        );
    }
    if let Some(code) = dto.classroom_code.as_deref().map(str::trim)
        && !code.is_empty()
        && refs.classroom(code).is_none()
    {
        return Some(
            Refusal::new("CLASSROOM_CODE_NOT_FOUND")
                .with("field", "classroomCode")
                .with("code", code),
        );
    }
    None
}

fn already_registered(dto: &BulkImportStudentRowDto, same_nis: bool) -> Refusal {
    if same_nis {
        Refusal::new("STUDENT_NIS_EXISTS")
            .with("field", "nis")
            .with("nis", &dto.nis)
    } else {
        Refusal::new("STUDENT_NISN_EXISTS")
            .with("field", "nisn")
            .with("nisn", &dto.nisn)
    }
}

fn build_result(
    row: usize,
    status: BulkImportRowStatus,
    issues: Vec<Refusal>,
    existing_id: Option<Uuid>,
    dto: BulkImportStudentRowDto,
) -> BulkImportRowResultDto {
    BulkImportRowResultDto {
        row,
        status,
        username: Some(dto.username.clone()),
        issues,
        existing_id,
        data: Some(dto),
    }
}
