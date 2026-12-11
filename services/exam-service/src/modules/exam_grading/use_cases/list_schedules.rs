use std::collections::HashMap;

use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_grading::domain::GradingSchedule;
use crate::modules::exam_grading::dtos::GradingScheduleQuery;
use crate::modules::exam_grading::repo::sessions::counts_by_schedule;
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleGradingQuery, find_schedules_for_grading,
};
use crate::state::ExamState;

use super::{PaginatedResult, read_scope};

async fn hydrate_schedules(
    state: &ExamState,
    schedules: Vec<ExamSchedule>,
) -> Result<Vec<GradingSchedule>, ExamError> {
    let classroom_ids: Vec<Uuid> = schedules.iter().map(|s| s.classroom_id).collect();
    let schedule_ids: Vec<Uuid> = schedules.iter().map(|s| s.id).collect();
    let (classrooms, counts) = tokio::try_join!(
        async {
            state
                .academic
                .classrooms_by_ids(&classroom_ids)
                .await
                .map_err(ExamError::from)
        },
        counts_by_schedule(&state.pool, &schedule_ids),
    )?;
    let room_names: HashMap<Uuid, Option<String>> =
        classrooms.into_iter().map(|c| (c.id, c.name)).collect();
    Ok(schedules
        .into_iter()
        .map(|schedule| {
            let classroom_name = room_names.get(&schedule.classroom_id).cloned().flatten();
            let sched_counts = counts.get(&schedule.id).copied().unwrap_or_default();
            GradingSchedule {
                schedule,
                classroom_name,
                counts: sched_counts,
            }
        })
        .collect())
}

pub(crate) async fn list_grading_schedules(
    state: &ExamState,
    user: &AuthenticatedUser,
    query: GradingScheduleQuery,
    now: DateTime<Utc>,
) -> Result<PaginatedResult<GradingSchedule>, ExamError> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(10).clamp(1, 1000);
    let semester_id = match query.semester_id {
        Some(id) => Some(id),
        None => state.academic.active_semester().await?.map(|s| s.id),
    };
    let Some(semester_id) = semester_id else {
        return Ok(PaginatedResult {
            data: Vec::new(),
            total: 0,
            page,
            limit,
        });
    };
    let mut scope = read_scope(state, user).await?;
    let pairs = if scope.is_all() {
        None
    } else {
        Some(scope.pairs_for(semester_id).await?)
    };
    let found = find_schedules_for_grading(
        &state.pool,
        &ExamScheduleGradingQuery {
            semester_id,
            pairs,
            now,
            page,
            limit,
            category: query.category,
        },
    )
    .await?;
    let data = hydrate_schedules(state, found.data).await?;
    Ok(PaginatedResult {
        data,
        total: found.total,
        page: found.page,
        limit: found.limit,
    })
}
