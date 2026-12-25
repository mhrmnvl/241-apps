use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_schedules::domain::ExamScheduleView;
use crate::modules::exam_schedules::dtos::ExamScheduleQuery;
use crate::modules::exam_schedules::repo;
use crate::modules::exam_schedules::repo::list::ScheduleListFilter;
use crate::state::ExamState;

use super::{scope_for, scope_target, with_classroom_names};

const DEFAULT_PAGE_LIMIT: i64 = 10;
const MAX_PAGE_LIMIT: i64 = 1000;

pub(crate) struct PaginatedScheduleViews {
    pub(crate) data: Vec<ExamScheduleView>,
    pub(crate) total: i64,
    pub(crate) page: i64,
    pub(crate) limit: i64,
}

pub(crate) async fn list_schedules(
    state: &ExamState,
    user: &AuthenticatedUser,
    query: ExamScheduleQuery,
) -> Result<PaginatedScheduleViews, AppError> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(1, MAX_PAGE_LIMIT);
    let offset = (page - 1).saturating_mul(limit);

    let mut scope = scope_for(state, user)?;
    let allowed_pairs = if scope.all_read() {
        None
    } else if let Some(sem) = state.academic.active_semester().await? {
        Some(scope.pairs_for(sem.id).await?)
    } else {
        Some(Vec::new())
    };

    let filter = ScheduleListFilter {
        classroom_id: query.classroom_id,
        package_id: query.package_id,
        status: query.status,
        from_date: query.from_date,
        to_date: query.to_date,
        category: query.category,
        allowed_pairs,
        limit,
        offset,
    };
    let (rows, total) = repo::list::find_all(&state.pool, &filter).await?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let (named, started) = tokio::try_join!(
        with_classroom_names(state, rows),
        repo::sessions::ids_with_sessions(&state.pool, &ids)
    )?;
    let data = named
        .into_iter()
        .map(|(schedule, classroom_name)| {
            let has_sessions = started.contains(&schedule.id);
            ExamScheduleView {
                schedule,
                classroom_name,
                has_sessions,
            }
        })
        .collect();
    Ok(PaginatedScheduleViews {
        data,
        total,
        page,
        limit,
    })
}

pub(crate) async fn get_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamScheduleView, AppError> {
    let found = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"))?;
    let mut scope = scope_for(state, user)?;
    scope
        .assert_can_read_schedule(&scope_target(&found))
        .await?;
    let (mut named, has_sessions) = tokio::try_join!(
        with_classroom_names(state, vec![found]),
        repo::sessions::has_sessions(&state.pool, id)
    )?;
    let (schedule, classroom_name) = named
        .pop()
        .ok_or_else(|| AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"))?;
    Ok(ExamScheduleView {
        schedule,
        classroom_name,
        has_sessions,
    })
}
