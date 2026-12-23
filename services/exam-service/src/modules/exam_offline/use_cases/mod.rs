pub(crate) mod build_sheet;
mod check_score_row;
pub(crate) mod import_scores;
pub(crate) mod list_schedules;
pub(crate) mod publish_offline;
pub(crate) mod publish_payload;
pub(crate) mod request_publish;
pub(crate) mod roster;
pub(crate) mod save_score;

use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_offline::repo::seats::SeatedStudent;
use crate::state::ExamState;

#[derive(Debug, Clone)]
pub(crate) struct StudentLabel {
    pub(crate) name: Option<String>,
    pub(crate) nis: Option<String>,
}

pub(crate) fn seated_student_ids(seats: &[SeatedStudent], classroom_id: Uuid) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    seats
        .iter()
        .filter(|s| s.classroom == classroom_id)
        .filter_map(|s| seen.insert(s.student).then_some(s.student))
        .collect()
}

pub(crate) async fn student_refs_by_ids(
    state: &ExamState,
    student_ids: &[Uuid],
) -> Result<HashMap<Uuid, StudentLabel>, AppError> {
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
    let names: HashMap<Uuid, String> = profiles.into_iter().map(|p| (p.user_id, p.name)).collect();
    Ok(students
        .into_iter()
        .map(|s| {
            let name = names.get(&s.user_id).cloned();
            (
                s.id,
                StudentLabel {
                    name,
                    nis: Some(s.nis),
                },
            )
        })
        .collect())
}

pub(crate) async fn best_effort_participant_numbers(
    state: &ExamState,
    student_ids: &[Uuid],
    semester_id: Uuid,
) -> HashMap<Uuid, String> {
    if student_ids.is_empty() {
        return HashMap::new();
    }
    state
        .student
        .lookup_participant_numbers(student_ids, semester_id)
        .await
        .unwrap_or_default()
}
