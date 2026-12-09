use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::lookups::domain::{StudentLookupItem, normalize_lookup_search};
use crate::platform::LookupOutcome;
use crate::platform::academic_lookup::ClassroomRef;
use crate::platform::identity_lookup::PersonProfileRef;
use crate::platform::student_lookup::StudentDirectoryRow;
use crate::state::CorrespondenceState;

fn build_classroom_map(classrooms: Vec<ClassroomRef>) -> HashMap<Uuid, String> {
    classrooms
        .into_iter()
        .map(|room| {
            let label = room
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or(room.code.trim())
                .to_owned();
            (room.id, label)
        })
        .collect()
}

fn map_student_item(
    row: StudentDirectoryRow,
    profiles: &HashMap<Uuid, PersonProfileRef>,
    classroom_map: &HashMap<Uuid, String>,
) -> StudentLookupItem {
    let profile = profiles.get(&row.user_id);
    StudentLookupItem {
        id: row.id,
        user_id: row.user_id,
        name: profile.map(|p| p.name.clone()).unwrap_or_default(),
        nis: row.nis,
        nisn: row.nisn,
        gender: profile.and_then(|p| p.gender.clone()),
        birth_place: profile.and_then(|p| p.birth_place.clone()),
        birth_date: profile.and_then(|p| p.birth_date.clone()),
        classroom_name: row
            .active_classroom_id
            .and_then(|cid| classroom_map.get(&cid).cloned()),
    }
}

fn matches_student(item: &StudentLookupItem, needle: &str) -> bool {
    item.name.to_lowercase().contains(needle)
        || item.nis.to_lowercase().contains(needle)
        || item.nisn.to_lowercase().contains(needle)
        || item
            .classroom_name
            .as_deref()
            .is_some_and(|name| name.to_lowercase().contains(needle))
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    search: Option<String>,
    limit: Option<usize>,
) -> Result<(Vec<StudentLookupItem>, bool), AppError> {
    let (needle, clamped_limit) = normalize_lookup_search(search, limit)?;
    let (students_outcome, active_year_outcome) = tokio::join!(
        state.student_lookup.list_active_students(),
        state.academic_lookup.get_active_academic_year()
    );
    if students_outcome.data.is_empty() {
        return Ok((
            Vec::new(),
            students_outcome.degraded || active_year_outcome.degraded,
        ));
    }
    let user_ids: Vec<Uuid> = students_outcome
        .data
        .iter()
        .map(|row| row.user_id)
        .collect();
    let classrooms_fut = async {
        match active_year_outcome.data {
            Some(ref year) => state.academic_lookup.list_classrooms(year.id).await,
            None => LookupOutcome::ok(Vec::new()),
        }
    };
    let (classrooms_outcome, profiles_outcome) = tokio::join!(
        classrooms_fut,
        state.identity_lookup.resolve_profiles(&user_ids)
    );
    let degraded = students_outcome.degraded
        || active_year_outcome.degraded
        || classrooms_outcome.degraded
        || profiles_outcome.degraded;
    let classroom_map = build_classroom_map(classrooms_outcome.data);
    let mut items: Vec<StudentLookupItem> = students_outcome
        .data
        .into_iter()
        .map(|row| map_student_item(row, &profiles_outcome.data, &classroom_map))
        .filter(|item| needle.as_deref().is_none_or(|q| matches_student(item, q)))
        .collect();
    items.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    items.truncate(clamped_limit);
    Ok((items, degraded))
}
