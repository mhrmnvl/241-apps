use std::collections::{BTreeSet, HashMap};

use platform_core::error::AppError;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::modules::students::domain::bulk_import_validation::validate_import_row;
use crate::modules::students::http::import_export_dto::{
    BulkImportRowResultDto, BulkImportRowStatus, BulkImportStudentRowDto,
    BulkImportStudentsResponseDto,
};
use crate::modules::students::repo::queries;
use crate::shared::excel::parser::parse_students_xlsx;
use crate::state::StudentState;

pub(crate) struct ResolvedAcademicRefs {
    pub grades: HashMap<i32, Uuid>,
    pub classrooms: HashMap<String, Uuid>,
}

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
    let refs = resolve_academic_refs(state, dtos.iter()).await?;
    let existing = load_existing_students(state, &dtos).await?;

    let mut seen = HashMap::new();
    let results: Vec<BulkImportRowResultDto> = dtos
        .into_iter()
        .enumerate()
        .map(|(idx, dto)| evaluate_row(idx + 2, dto, &refs, &existing, &mut seen))
        .collect();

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

pub(crate) async fn resolve_academic_refs<'a>(
    state: &StudentState,
    rows: impl Iterator<Item = &'a BulkImportStudentRowDto>,
) -> Result<ResolvedAcademicRefs, AppError> {
    let mut level_set = BTreeSet::new();
    let mut code_set = BTreeSet::new();
    for row in rows {
        if let Some(level) = row.grade {
            level_set.insert(level);
        }
        if let Some(code) = row.classroom_code.as_deref().map(str::trim)
            && !code.is_empty()
        {
            code_set.insert(code.to_owned());
        }
    }
    let mut grades = HashMap::with_capacity(level_set.len());
    for level in level_set {
        if let Some(grade) = state.academic_lookup.find_grade_by_level(level).await? {
            grades.insert(level, grade.id);
        }
    }
    let mut classrooms = HashMap::with_capacity(code_set.len());
    for code in code_set {
        if let Some(classroom) = state.academic_lookup.find_classroom_by_code(&code).await? {
            classrooms.insert(code, classroom.id);
        }
    }
    Ok(ResolvedAcademicRefs { grades, classrooms })
}

fn evaluate_row(
    row: usize,
    dto: BulkImportStudentRowDto,
    refs: &ResolvedAcademicRefs,
    existing_lookup: &ExistingStudentLookup,
    seen: &mut HashMap<String, usize>,
) -> BulkImportRowResultDto {
    let dup_error = track_file_duplicate(&dto, row, seen);
    let dup_nis = existing_lookup.by_nis.get(&dto.nis).copied();
    let dup_nisn = existing_lookup.by_nisn.get(&dto.nisn).copied();
    let existing = dup_nis.or(dup_nisn);
    let errors = validate_import_row(&dto);

    if !errors.is_empty() {
        let suffix = existing.map_or_else(String::new, |_| {
            format!("; {}", existing_conflict_message(&dto, dup_nis.is_some()))
        });
        let msg = format!("Validation failed: {}{suffix}", errors.join("; "));
        return build_result(row, BulkImportRowStatus::Failed, Some(msg), existing, dto);
    }
    if let Some(msg) = missing_academic_ref_error(&dto, refs) {
        return build_result(row, BulkImportRowStatus::Failed, Some(msg), None, dto);
    }
    if existing.is_some() {
        let msg = existing_conflict_message(&dto, dup_nis.is_some());
        return build_result(row, BulkImportRowStatus::Conflict, Some(msg), existing, dto);
    }
    if let Some(msg) = dup_error {
        return build_result(row, BulkImportRowStatus::Conflict, Some(msg), None, dto);
    }
    build_result(row, BulkImportRowStatus::Success, None, None, dto)
}

fn track_file_duplicate(
    dto: &BulkImportStudentRowDto,
    row_number: usize,
    seen: &mut HashMap<String, usize>,
) -> Option<String> {
    let mut duplicate = None;
    for (label, value) in [("NIS", dto.nis.as_str()), ("NISN", dto.nisn.as_str())] {
        if value.is_empty() {
            continue;
        }
        let key = format!("{label}:{value}");
        if let Some(&first_row) = seen.get(&key) {
            duplicate.get_or_insert_with(|| {
                format!("{label} \"{value}\" is duplicated in this file (row {first_row})")
            });
        } else {
            seen.insert(key, row_number);
        }
    }
    duplicate
}

fn missing_academic_ref_error(
    dto: &BulkImportStudentRowDto,
    refs: &ResolvedAcademicRefs,
) -> Option<String> {
    if let Some(level) = dto.grade
        && !refs.grades.contains_key(&level)
    {
        return Some(format!("Tingkat {level} not found"));
    }
    if let Some(code) = dto.classroom_code.as_deref().map(str::trim)
        && !code.is_empty()
        && !refs.classrooms.contains_key(code)
    {
        return Some(format!("Classroom with code \"{code}\" not found"));
    }
    None
}

fn existing_conflict_message(dto: &BulkImportStudentRowDto, dup_nis: bool) -> String {
    if dup_nis {
        format!("NIS \"{}\" is already registered", dto.nis)
    } else {
        format!("NISN \"{}\" is already registered", dto.nisn)
    }
}

fn build_result(
    row: usize,
    status: BulkImportRowStatus,
    error: Option<String>,
    existing_id: Option<Uuid>,
    dto: BulkImportStudentRowDto,
) -> BulkImportRowResultDto {
    BulkImportRowResultDto {
        row,
        status,
        identifier: Some(dto.identifier.clone()),
        error,
        existing_id,
        data: Some(dto),
    }
}
