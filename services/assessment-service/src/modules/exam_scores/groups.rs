use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::repo::{self, ExamScorePageFilter};
use super::use_cases::{fetch_classroom_names, resolve_read_scope};
use crate::state::AssessmentState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreGroupDto {
    pub classroom_id: Uuid,
    #[sqlx(default)]
    pub classroom_name: Option<String>,
    pub subject_id: Uuid,
    pub event_id: Option<Uuid>,
    pub semester_id: Uuid,
    pub event_name: Option<String>,
    pub grade_id: Uuid,
    pub exam_type: Option<String>,
    pub exam_title: String,
}

pub(crate) async fn list_exam_score_groups(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    requested_semester_id: Option<Uuid>,
) -> Result<Vec<ExamScoreGroupDto>, AppError> {
    let (semester_id, pairs) = resolve_read_scope(state, user, requested_semester_id).await?;
    let filter = ExamScorePageFilter {
        semester_id,
        grade_id: None,
        classroom_id: None,
        subject_id: None,
        pairs,
    };
    let mut groups = repo::find_groups(&state.pool, &filter).await?;
    if groups.is_empty() {
        return Ok(groups);
    }
    let classrooms: HashSet<Uuid> = groups.iter().map(|group| group.classroom_id).collect();
    let names = fetch_classroom_names(state, &Vec::from_iter(classrooms)).await;
    for group in &mut groups {
        group.classroom_name = names.get(&group.classroom_id).cloned();
    }
    Ok(groups)
}
