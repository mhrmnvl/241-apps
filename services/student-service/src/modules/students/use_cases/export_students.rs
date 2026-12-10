use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::modules::students::domain::sort::sort_students;
use crate::modules::students::domain::{StudentDto, StudentSortKey};
use crate::modules::students::repo::queries::{self, ListDbSpec};
use crate::modules::students::use_cases::enrich::{decorate_students, filter_students};
use crate::shared::date::parse_flexible_date;
use crate::shared::excel::ExportStudentRow;
use crate::shared::excel::writer::build_students_export;
use crate::state::StudentState;

pub(crate) struct ExportStudentsFilter {
    pub search: Option<String>,
    pub classroom_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

pub(crate) async fn execute(
    state: &StudentState,
    filter: &ExportStudentsFilter,
) -> Result<Vec<u8>, AppError> {
    let spec = ListDbSpec {
        status: None,
        grade_id: None,
        semester_id: None,
        classroom_id: filter.classroom_id,
    };
    let rows = queries::list_with_enrollments(&state.pool, &spec).await?;
    let decorated = decorate_students(state, rows).await?;
    let mut filtered = filter_students(decorated, filter.search.as_deref(), filter.is_active);
    sort_students(&mut filtered, Some(StudentSortKey::Name), SortOrder::Asc);
    let export_rows: Vec<ExportStudentRow> = filtered.into_iter().map(to_export_row).collect();
    spawn_blocking(move || build_students_export(&export_rows))
        .await
        .map_err(|err| AppError::internal(format!("excel export task failed: {err}")))?
}

fn to_export_row(student: StudentDto) -> ExportStudentRow {
    let profile = student.user.profile;
    let birth_date = profile
        .as_ref()
        .and_then(|p| p.birth_date.as_deref())
        .map(format_birth_date)
        .unwrap_or_default();
    let classroom_code = student
        .enrollments
        .into_iter()
        .next()
        .map(|item| item.classroom.code)
        .filter(|code| !code.is_empty());
    ExportStudentRow {
        nis: student.nis,
        nisn: student.nisn,
        name: profile
            .as_ref()
            .and_then(|p| p.name.clone())
            .unwrap_or_default(),
        nik: profile
            .as_ref()
            .and_then(|p| p.nik.clone())
            .unwrap_or_default(),
        gender: profile.as_ref().and_then(|p| p.gender.clone()),
        birth_place: profile
            .as_ref()
            .and_then(|p| p.birth_place.clone())
            .unwrap_or_default(),
        birth_date,
        email: profile.as_ref().and_then(|p| p.email.clone()),
        phone: profile.as_ref().and_then(|p| p.phone.clone()),
        grade_level: student.grade.map(|g| g.level),
        classroom_code,
        status: student.status.as_str().to_owned(),
        identifier: student.user.identifier,
        is_active: student.user.is_active,
    }
}

fn format_birth_date(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    parse_flexible_date(trimmed).map_or_else(
        |_| trimmed.to_owned(),
        |date| date.format("%Y-%m-%d").to_string(),
    )
}
