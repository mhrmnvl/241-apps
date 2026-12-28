use std::collections::{HashMap, HashSet};

use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use crate::clients::academic::SemesterContext;
use crate::modules::exam_activities::domain::{
    ActivityDetail, ActivityDetailSchedule, ExamActivity, NamedActivity,
};
use crate::modules::exam_activities::repo;
use crate::shared::policy::{ExamCategory, category_of};
use crate::state::ExamState;

use super::{scope_for, scope_target};

pub(super) async fn list_visible_in_semester(
    state: &ExamState,
    user: &AuthenticatedUser,
    semester_id: Uuid,
    category: Option<ExamCategory>,
) -> Result<Vec<ExamActivity>, AppError> {
    let rows = repo::read::list_by_semester(&state.pool, semester_id, category).await?;
    let mut scope = scope_for(state, user)?;
    if scope.all_read() {
        return Ok(rows);
    }
    let user_id = user.user_uuid()?;
    let need_rooms: Vec<Uuid> = rows
        .iter()
        .filter(|row| {
            category_of(row.exam_type) != ExamCategory::Exam && row.created_by_id != user_id
        })
        .map(|row| row.id)
        .collect();
    let rooms_by_act =
        repo::read::list_schedule_classrooms_by_activities(&state.pool, &need_rooms).await?;
    scope
        .filter_activities(rows, |row| {
            let rooms = rooms_by_act.get(&row.id).cloned();
            scope_target(row, rooms)
        })
        .await
}

pub(super) async fn enrich_named(
    state: &ExamState,
    activities: Vec<ExamActivity>,
) -> Result<Vec<NamedActivity>, AppError> {
    let subject_ids: Vec<Uuid> = activities
        .iter()
        .map(|row| row.subject_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let grade_ids: Vec<Uuid> = activities
        .iter()
        .map(|row| row.grade_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let subjects: HashMap<Uuid, String> = state
        .academic
        .subjects_by_ids(&subject_ids)
        .await?
        .into_iter()
        .map(|row| (row.id, row.name))
        .collect();
    let grades: HashMap<Uuid, String> = state
        .academic
        .grades_by_ids(&grade_ids)
        .await?
        .into_iter()
        .map(|row| {
            let name = row.name.unwrap_or_else(|| row.level.to_string());
            (row.id, name)
        })
        .collect();
    Ok(activities
        .into_iter()
        .map(|activity| {
            let subject_name = subjects.get(&activity.subject_id).cloned();
            let grade_name = grades.get(&activity.grade_id).cloned();
            NamedActivity {
                activity,
                subject_name,
                grade_name,
            }
        })
        .collect())
}

pub(super) async fn list_named_with_semester(
    state: &ExamState,
    user: &AuthenticatedUser,
    category: Option<ExamCategory>,
) -> Result<Option<(SemesterContext, Vec<NamedActivity>)>, AppError> {
    let Some(semester) = state.academic.active_semester().await? else {
        return Ok(None);
    };
    let activities = list_visible_in_semester(state, user, semester.id, category).await?;
    let named = enrich_named(state, activities).await?;
    Ok(Some((semester, named)))
}

pub(crate) async fn list_named_activities(
    state: &ExamState,
    user: &AuthenticatedUser,
    category: Option<ExamCategory>,
) -> Result<Vec<NamedActivity>, AppError> {
    let Some((_, named)) = list_named_with_semester(state, user, category).await? else {
        return Ok(Vec::new());
    };
    Ok(named)
}

pub(crate) async fn find_one_activity(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ActivityDetail, AppError> {
    let activity = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_ACTIVITY_NOT_FOUND"))?;
    let mut scope = scope_for(state, user)?;
    let rows = repo::read::list_schedules(&state.pool, id).await?;
    let classroom_ids: Vec<Uuid> = rows.iter().map(|r| r.classroom_id).collect();
    scope
        .assert_can_read_activity(&scope_target(&activity, Some(classroom_ids.clone())))
        .await?;
    let unique_ids: Vec<Uuid> = classroom_ids
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let names: HashMap<Uuid, Option<String>> = state
        .academic
        .classrooms_by_ids(&unique_ids)
        .await?
        .into_iter()
        .map(|room| (room.id, room.name))
        .collect();
    let schedules = rows
        .into_iter()
        .map(|row| ActivityDetailSchedule {
            schedule_id: row.id,
            classroom_id: row.classroom_id,
            classroom_name: names.get(&row.classroom_id).cloned().flatten(),
            starts_at: row.starts_at,
            ends_at: row.ends_at,
        })
        .collect();
    let activity = enrich_named(state, vec![activity])
        .await?
        .pop()
        .ok_or_else(|| AppError::not_found("EXAM_ACTIVITY_NOT_FOUND"))?;
    Ok(ActivityDetail {
        activity,
        schedules,
    })
}

pub(crate) async fn issue_participant_numbers(
    state: &ExamState,
    activity_id: Uuid,
) -> Result<bool, AppError> {
    let activity = repo::read::find_by_id(&state.pool, activity_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_ACTIVITY_NOT_FOUND"))?;
    match state
        .student
        .issue_participant_numbers(activity.semester_id)
        .await
    {
        Ok(_) => Ok(true),
        Err(err) => {
            tracing::warn!(
                semester_id = %activity.semester_id,
                error = %err,
                "Participant numbers unavailable for semester"
            );
            Ok(false)
        }
    }
}
