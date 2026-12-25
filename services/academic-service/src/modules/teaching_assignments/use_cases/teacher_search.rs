use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::teaching_assignments::repo::internal_queries;
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

pub(super) async fn find_teacher_ids(
    state: &AcademicState,
    semester_id: Option<Uuid>,
    search: Option<&str>,
) -> Result<Option<Vec<Uuid>>, AppError> {
    let wanted = search.unwrap_or_default().trim().to_lowercase();
    if wanted.is_empty() {
        return Ok(None);
    }
    let ids = internal_queries::list_teacher_ids(&state.pool, semester_id).await?;
    let teachers = resolve_employee_refs(
        &ids,
        state.employee_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    let matches = teachers
        .into_values()
        .filter(|teacher| {
            teacher
                .user
                .as_ref()
                .is_some_and(|user| user.profile.name.to_lowercase().contains(&wanted))
        })
        .map(|teacher| teacher.id)
        .collect();
    Ok(Some(matches))
}
