use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::http::import_export_dto::BulkImportStudentRowDto;
use crate::state::StudentState;

#[derive(Default)]
pub(crate) struct AcademicRefs {
    pub grades: HashMap<i32, Uuid>,
    classrooms: HashMap<String, Uuid>,
}

impl AcademicRefs {
    pub(crate) fn classroom(&self, code: &str) -> Option<Uuid> {
        self.classrooms.get(&code.trim().to_lowercase()).copied()
    }
}

pub(crate) async fn load_academic_refs<'a>(
    state: &StudentState,
    mut rows: impl Iterator<Item = &'a BulkImportStudentRowDto>,
) -> Result<AcademicRefs, AppError> {
    if !rows.any(|row| row.grade.is_some() || row.classroom_code.is_some()) {
        return Ok(AcademicRefs::default());
    }
    let (grades, classrooms) = tokio::try_join!(
        state.academic_lookup.list_active_grades(),
        state.academic_lookup.list_active_classrooms(),
    )?;
    Ok(AcademicRefs {
        grades: grades.into_iter().map(|g| (g.level, g.id)).collect(),
        classrooms: classrooms
            .into_iter()
            .map(|c| (c.code.to_lowercase(), c.id))
            .collect(),
    })
}
