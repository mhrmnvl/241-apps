use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::personal_data::{
    format_family_status_label, parent_contacts, resolve_personal_data_parties,
};
use crate::modules::students::domain::{StudentIdsInput, StudentPersonalDataDto};
use crate::modules::students::repo::personal_data_read;
use crate::modules::students::use_cases::enrich::unique_ids;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: &StudentIdsInput,
) -> Result<Vec<StudentPersonalDataDto>, AppError> {
    input.validate()?;
    if input.ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = personal_data_read::list_personal_data_by_ids(&state.pool, &input.ids).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let grade_ids = unique_ids(rows.iter().filter_map(|r| r.student.admitted_grade_id));
    let occupation_ids = unique_ids(
        rows.iter()
            .flat_map(|r| r.parents.iter().map(|p| p.occupation_id)),
    );

    let (grades, occupations) = tokio::try_join!(
        state.academic_lookup.list_grades_by_ids(&grade_ids),
        state
            .academic_lookup
            .list_occupations_by_ids(&occupation_ids),
    )?;

    let grade_names: HashMap<Uuid, String> = grades
        .into_iter()
        .filter_map(|g| g.name.map(|name| (g.id, name)))
        .collect();
    let occupation_names: HashMap<Uuid, String> =
        occupations.into_iter().map(|o| (o.id, o.name)).collect();

    rows.into_iter()
        .map(|row| {
            let (father, mother, guardian) =
                resolve_personal_data_parties(&row.parents, &occupation_names);
            let admitted_grade_name = row
                .student
                .admitted_grade_id
                .and_then(|gid| grade_names.get(&gid).cloned());
            Ok(StudentPersonalDataDto {
                id: row.student.id,
                user_id: row.student.user_id,
                child_order: row.student.child_order,
                family_status: format_family_status_label(row.student.family_status.as_deref()),
                previous_school_name: row.student.previous_school_name,
                admitted_at: row.student.admitted_at.map(jiff_sqlx::Date::to_jiff),
                admitted_grade_name,
                father,
                mother,
                guardian,
                parent_contacts: parent_contacts(row.parents)?,
            })
        })
        .collect()
}
