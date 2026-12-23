use std::collections::{BTreeSet, HashMap};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::http::import_export_dto::BulkImportStudentRowDto;
use crate::state::StudentState;

pub(crate) struct ResolvedAcademicRefs {
    pub grades: HashMap<i32, Uuid>,
    pub classrooms: HashMap<String, Uuid>,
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
