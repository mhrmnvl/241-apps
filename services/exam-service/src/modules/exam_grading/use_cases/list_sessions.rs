use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use uuid::Uuid;

use crate::modules::exam_grading::domain::GradingSessionRow;
use crate::modules::exam_grading::dtos::GradingSessionQuery;
use crate::modules::exam_grading::repo::sessions::find_current_sessions;
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleKind, find_makeups_of, list_schedule_participants,
};
use crate::modules::exam_sessions::ExamSessionStatus;
use crate::state::ExamState;

use super::session_rows::{RowEntry, hydrate_session_rows};
use super::{PaginatedResult, authorize_read_schedule};

const ROSTER_LIMIT: i64 = 1000;

async fn roster_student_ids(state: &ExamState, classroom_id: Uuid, semester_id: Uuid) -> Vec<Uuid> {
    state
        .student
        .list_active_enrollments_by_classroom(classroom_id, semester_id)
        .await
        .map_or_default(|rows| rows.into_iter().map(|e| e.student_id).collect())
}

async fn list_filtered_page(
    state: &ExamState,
    schedule: &ExamSchedule,
    makeup_ids: &[Uuid],
    paging: NormalizedPagination,
    status: Option<ExamSessionStatus>,
) -> Result<PaginatedResult<GradingSessionRow>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = paging;
    let (sessions, total) =
        find_current_sessions(&state.pool, schedule.id, makeup_ids, status, limit, offset).await?;
    let entries: Vec<RowEntry> = sessions
        .into_iter()
        .map(|s| RowEntry {
            student_id: s.student_id,
            makeup: s.schedule_id != schedule.id,
            session: Some(s),
        })
        .collect();
    let data = hydrate_session_rows(state, entries, schedule.semester_id).await?;
    Ok(PaginatedResult {
        data,
        total,
        page,
        limit,
    })
}

async fn makeup_participant_ids(
    state: &ExamState,
    makeup_ids: &[Uuid],
) -> Result<HashSet<Uuid>, AppError> {
    let mut on_makeup = HashSet::new();
    for &mid in makeup_ids {
        for p in list_schedule_participants(&state.pool, mid).await? {
            on_makeup.insert(p.student_id);
        }
    }
    Ok(on_makeup)
}

async fn list_regular_roster_page(
    state: &ExamState,
    schedule: &ExamSchedule,
    makeup_ids: &[Uuid],
    paging: NormalizedPagination,
) -> Result<PaginatedResult<GradingSessionRow>, AppError> {
    let (current, _) =
        find_current_sessions(&state.pool, schedule.id, makeup_ids, None, ROSTER_LIMIT, 0).await?;
    let sat: HashSet<Uuid> = current.iter().map(|s| s.student_id).collect();
    let on_makeup = makeup_participant_ids(state, makeup_ids).await?;
    let roster = roster_student_ids(state, schedule.classroom_id, schedule.semester_id).await;
    let mut entries: Vec<RowEntry> = current
        .into_iter()
        .map(|s| RowEntry {
            student_id: s.student_id,
            makeup: s.schedule_id != schedule.id,
            session: Some(s),
        })
        .collect();
    let session_count = entries.len();
    for sid in roster {
        if !sat.contains(&sid) {
            entries.push(RowEntry {
                student_id: sid,
                session: None,
                makeup: on_makeup.contains(&sid),
            });
        }
    }
    let mut rows = hydrate_session_rows(state, entries, schedule.semester_id).await?;
    let mut absent_rows = rows.split_off(session_count);
    absent_rows.sort_by(|a, b| {
        let left = a.student_name.as_deref().unwrap_or("");
        let right = b.student_name.as_deref().unwrap_or("");
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then_with(|| left.cmp(right))
            .then_with(|| a.student_id.cmp(&b.student_id))
    });
    rows.extend(absent_rows);
    let (data, total) = paging.slice(rows);
    Ok(PaginatedResult {
        data,
        total,
        page: paging.page,
        limit: paging.limit,
    })
}

pub(crate) async fn list_grading_sessions(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    query: GradingSessionQuery,
) -> Result<PaginatedResult<GradingSessionRow>, AppError> {
    let schedule = authorize_read_schedule(state, user, schedule_id).await?;
    let paging = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let makeups = if schedule.kind == ExamScheduleKind::Regular {
        find_makeups_of(&state.pool, schedule_id).await?
    } else {
        Vec::new()
    };
    let makeup_ids: Vec<Uuid> = makeups.iter().map(|m| m.id).collect();
    if query.status.is_some() || schedule.kind != ExamScheduleKind::Regular {
        return list_filtered_page(state, &schedule, &makeup_ids, paging, query.status).await;
    }
    list_regular_roster_page(state, &schedule, &makeup_ids, paging).await
}
