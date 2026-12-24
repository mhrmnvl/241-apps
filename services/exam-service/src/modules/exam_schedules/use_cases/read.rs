use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use uuid::Uuid;

use crate::modules::exam_schedules::domain::ExamScheduleView;
use crate::modules::exam_schedules::dtos::ExamScheduleQuery;
use crate::modules::exam_schedules::repo;
use crate::modules::exam_schedules::repo::list::ScheduleListFilter;
use crate::state::ExamState;

use super::{scope_for, scope_target, with_classroom_names};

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
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;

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
        date_from: query.date_from,
        date_to: query.date_to,
        category: query.category,
        allowed_pairs,
        limit: page.limit,
        offset: page.offset,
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
        page: page.page,
        limit: page.limit,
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
