use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::{ExamSessionAuditLog, RoomAccessService};
use crate::modules::exam_schedules::{ExamScheduleKind, find_schedule_by_id};
use crate::modules::exam_sessions::domain::{ExamSession, SessionTimelineEntry, TimelineKind};
use crate::modules::exam_sessions::dtos::{ScheduleSessionDto, ScheduleSessionsQuery};
use crate::modules::exam_sessions::repo;
use crate::shared::schedule_scope::{ScheduleScope, ScheduleScopeTarget};
use crate::state::ExamState;

const DEFAULT_PAGE_LIMIT: i64 = 10;
const MAX_PAGE_LIMIT: i64 = 1_000;

pub struct PaginatedScheduleSessions {
    pub data: Vec<ScheduleSessionDto>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
}

async fn resolve_student_meta(
    state: &ExamState,
    student_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<
    (
        HashMap<Uuid, (Option<String>, Option<String>)>,
        HashMap<Uuid, String>,
    ),
    ExamError,
> {
    if student_ids.is_empty() {
        return Ok((HashMap::new(), HashMap::new()));
    }
    let students = state.student.students_by_ids(student_ids).await?;
    let user_ids: Vec<Uuid> = students.iter().map(|s| s.user_id).collect();
    let profiles = state
        .identity_directory
        .profiles_by_user_ids(&user_ids)
        .await
        .unwrap_or_default();
    let by_user: HashMap<Uuid, String> =
        profiles.into_iter().map(|p| (p.user_id, p.name)).collect();
    let refs = students
        .into_iter()
        .map(|s| {
            let name = by_user.get(&s.user_id).cloned();
            (s.id, (name, Some(s.nis)))
        })
        .collect();
    let numbers = state
        .student
        .lookup_participant_numbers(student_ids, semester_id)
        .await
        .unwrap_or_default();
    Ok((refs, numbers))
}

pub async fn list_schedule_sessions(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    query: ScheduleSessionsQuery,
) -> Result<PaginatedScheduleSessions, ExamError> {
    let schedule = find_schedule_by_id(&state.pool, schedule_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal tidak ditemukan"))?;
    let mut scope = ScheduleScope::for_user(state.hr.clone(), state.academic.clone(), user)?;
    let target = ScheduleScopeTarget {
        exam_type: schedule.exam_type,
        is_makeup: schedule.kind == ExamScheduleKind::Makeup,
        subject_id: schedule.subject_id.unwrap_or_else(Uuid::nil),
        classroom_id: schedule.classroom_id,
        semester_id: schedule.semester_id,
        created_by_id: Some(schedule.created_by_id),
    };
    scope.assert_can_read_schedule(&target).await?;

    let page = query.page.unwrap_or(1).max(1);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(1, MAX_PAGE_LIMIT);
    let offset = (page - 1).saturating_mul(limit);
    let (sessions, total) =
        repo::sessions::find_page_by_schedule(&state.pool, schedule_id, limit, offset).await?;
    let student_ids: Vec<Uuid> = sessions.iter().map(|s| s.student_id).collect();
    let (refs, numbers) = resolve_student_meta(state, &student_ids, schedule.semester_id).await?;
    let data = sessions
        .into_iter()
        .map(|s| {
            let sid = s.student_id;
            let (name, nis) = refs
                .get(&sid)
                .map_or((None, None), |(n, i)| (n.clone(), i.clone()));
            let pnum = numbers.get(&sid).cloned();
            ScheduleSessionDto::from_session(&s, name, nis, pnum)
        })
        .collect();
    Ok(PaginatedScheduleSessions {
        data,
        total,
        page,
        limit,
    })
}

async fn authorize_session_view(
    state: &ExamState,
    user: &AuthenticatedUser,
    session: &ExamSession,
) -> Result<(), ExamError> {
    match session.room_id {
        None => RoomAccessService::assert_can_view_without_room(user),
        Some(room_id) => {
            RoomAccessService::new(&state.pool)
                .assert_can_view(user, room_id)
                .await?;
            Ok(())
        }
    }
}

pub async fn list_session_audit_logs(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
) -> Result<Vec<ExamSessionAuditLog>, ExamError> {
    let session = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Sesi ujian tidak ditemukan"))?;
    authorize_session_view(state, user, &session).await?;
    repo::events::list_audit_logs_by_session(&state.pool, session_id).await
}

pub async fn get_session_timeline(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
) -> Result<Vec<SessionTimelineEntry>, ExamError> {
    let session = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Sesi ujian tidak ditemukan"))?;
    authorize_session_view(state, user, &session).await?;
    let (events, audits) = tokio::try_join!(
        repo::events::list_session_events(&state.pool, session_id),
        repo::events::list_audit_logs_by_session(&state.pool, session_id)
    )?;
    let mut rows = Vec::with_capacity(events.len() + audits.len());
    for ev in events {
        rows.push(SessionTimelineEntry {
            id: ev.id,
            kind: TimelineKind::Event,
            occurred_at: ev.occurred_at,
            event_type: Some(ev.event_type),
            action: None,
            is_violation: ev.is_violation,
            detail: ev.detail,
            actor_id: None,
            reason: None,
            metadata: json!({}),
        });
    }
    for log in audits {
        rows.push(SessionTimelineEntry {
            id: log.id,
            kind: TimelineKind::Audit,
            occurred_at: log.created_at,
            event_type: None,
            action: Some(log.action),
            is_violation: false,
            detail: None,
            actor_id: Some(log.actor_id),
            reason: Some(log.reason),
            metadata: log.metadata,
        });
    }
    rows.sort_by(|a, b| {
        a.occurred_at
            .cmp(&b.occurred_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(rows)
}
