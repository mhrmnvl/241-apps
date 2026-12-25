use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::state::ExamState;
use platform_core::gender::UserGender;

pub(crate) struct StudentDirectoryEntry {
    pub(crate) nis: String,
    pub(crate) name: Option<String>,
    pub(crate) gender: Option<UserGender>,
}

pub(crate) async fn resolve_student_directory(
    state: &ExamState,
    student_ids: &[Uuid],
) -> Result<HashMap<Uuid, StudentDirectoryEntry>, AppError> {
    if student_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let students = state.student.students_by_ids(student_ids).await?;
    if students.is_empty() {
        return Ok(HashMap::new());
    }
    let user_ids: Vec<Uuid> = students.iter().map(|s| s.user_id).collect();
    let profiles = state
        .identity_directory
        .profiles_by_user_ids(&user_ids)
        .await?;
    let by_user: HashMap<Uuid, (String, Option<UserGender>)> = profiles
        .into_iter()
        .map(|p| {
            (
                p.user_id,
                (p.name, p.gender.as_deref().and_then(|raw| raw.parse().ok())),
            )
        })
        .collect();
    Ok(students
        .into_iter()
        .map(|s| {
            let (name, gender) = by_user
                .get(&s.user_id)
                .map_or((None, None), |(n, g)| (Some(n.clone()), *g));
            (
                s.id,
                StudentDirectoryEntry {
                    nis: s.nis,
                    name,
                    gender,
                },
            )
        })
        .collect())
}

pub(crate) async fn resolve_classroom_levels(
    state: &ExamState,
    classroom_ids: &[Uuid],
) -> Result<HashMap<Uuid, i32>, AppError> {
    if classroom_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let classrooms = state.academic.classrooms_by_ids(classroom_ids).await?;
    let grade_ids: Vec<Uuid> = classrooms.iter().map(|c| c.grade_id).collect();
    let grades = state.academic.grades_by_ids(&grade_ids).await?;
    let level_of: HashMap<Uuid, i32> = grades.into_iter().map(|g| (g.id, g.level)).collect();
    Ok(classrooms
        .into_iter()
        .filter_map(|c| level_of.get(&c.grade_id).map(|&lvl| (c.id, lvl)))
        .collect())
}

pub(crate) async fn resolve_staff_names_best_effort(
    state: &ExamState,
    user_ids: &[Uuid],
) -> HashMap<Uuid, String> {
    if user_ids.is_empty() {
        return HashMap::new();
    }
    match state
        .identity_directory
        .profiles_by_user_ids(user_ids)
        .await
    {
        Ok(rows) => rows.into_iter().map(|p| (p.user_id, p.name)).collect(),
        Err(err) => {
            tracing::warn!(error = %err, "staff profile lookup failed for print pack");
            HashMap::new()
        }
    }
}
