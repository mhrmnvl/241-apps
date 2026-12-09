use std::collections::{BTreeSet, HashMap};

use platform_core::error::AppError;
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

struct FileDuplicate {
    label: &'static str,
    value: String,
    first_row: usize,
}

pub(crate) async fn execute(
    state: &StudentState,
    bytes: &[u8],
) -> Result<BulkImportStudentsResponseDto, AppError> {
    let parsed = parse_students_xlsx(bytes)?;
    let dtos: Vec<BulkImportStudentRowDto> = parsed
        .into_iter()
        .map(BulkImportStudentRowDto::from)
        .collect();
    let refs = resolve_academic_refs(state, dtos.iter()).await?;

    let mut seen = HashMap::new();
    let mut results = Vec::with_capacity(dtos.len());
    for (idx, dto) in dtos.into_iter().enumerate() {
        results.push(evaluate_row(state, idx + 2, dto, &refs, &mut seen).await?);
    }

    let success = count_status(&results, BulkImportRowStatus::Success);
    let failed = count_status(&results, BulkImportRowStatus::Failed);
    let conflict = count_status(&results, BulkImportRowStatus::Conflict);
    Ok(BulkImportStudentsResponseDto {
        total: results.len(),
        success,
        failed,
        conflict,
        results,
    })
}

fn count_status(results: &[BulkImportRowResultDto], target: BulkImportRowStatus) -> usize {
    results.iter().filter(|r| r.status == target).count()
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

async fn evaluate_row(
    state: &StudentState,
    row_number: usize,
    dto: BulkImportStudentRowDto,
    refs: &ResolvedAcademicRefs,
    seen: &mut HashMap<String, usize>,
) -> Result<BulkImportRowResultDto, AppError> {
    let duplicate = track_file_duplicate(&dto, row_number, seen);
    let dup_nis = queries::find_id_by_nis(&state.pool, &dto.nis).await?;
    let dup_nisn = queries::find_id_by_nisn(&state.pool, &dto.nisn).await?;
    let existing = dup_nis.or(dup_nisn);
    let errors = validate_import_row(&dto);
    Ok(classify_row(
        row_number,
        dto,
        &errors,
        refs,
        existing,
        dup_nis.is_some(),
        duplicate,
    ))
}

fn track_file_duplicate(
    dto: &BulkImportStudentRowDto,
    row_number: usize,
    seen: &mut HashMap<String, usize>,
) -> Option<FileDuplicate> {
    let mut duplicate = None;
    for (label, value) in [("NIS", dto.nis.as_str()), ("NISN", dto.nisn.as_str())] {
        if value.is_empty() {
            continue;
        }
        let key = format!("{label}:{value}");
        if let Some(&first_row) = seen.get(&key) {
            if duplicate.is_none() {
                duplicate = Some(FileDuplicate {
                    label,
                    value: value.to_owned(),
                    first_row,
                });
            }
        } else {
            seen.insert(key, row_number);
        }
    }
    duplicate
}

fn classify_row(
    row: usize,
    dto: BulkImportStudentRowDto,
    errors: &[String],
    refs: &ResolvedAcademicRefs,
    existing: Option<Uuid>,
    dup_nis: bool,
    duplicate: Option<FileDuplicate>,
) -> BulkImportRowResultDto {
    if !errors.is_empty() {
        let suffix = existing.map_or_else(String::new, |_| {
            format!("; {}", existing_conflict_message(&dto, dup_nis))
        });
        let msg = format!("Validation failed: {}{suffix}", errors.join("; "));
        return build_result(row, BulkImportRowStatus::Failed, Some(msg), existing, dto);
    }
    if let Some(msg) = missing_academic_ref_error(&dto, refs) {
        return build_result(row, BulkImportRowStatus::Failed, Some(msg), None, dto);
    }
    if existing.is_some() {
        let msg = existing_conflict_message(&dto, dup_nis);
        return build_result(row, BulkImportRowStatus::Conflict, Some(msg), existing, dto);
    }
    if let Some(dup) = duplicate {
        let msg = format!(
            "{} \"{}\" is duplicated in this file (row {})",
            dup.label, dup.value, dup.first_row
        );
        return build_result(row, BulkImportRowStatus::Conflict, Some(msg), None, dto);
    }
    build_result(row, BulkImportRowStatus::Success, None, None, dto)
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
