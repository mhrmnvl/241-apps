pub mod admin_read;
pub mod admin_recovery;
pub mod admin_reopen_reset;
pub mod answers;
pub mod finalize;
pub mod heartbeat;
pub mod lifecycle_gate;
pub mod list_my_exams;
pub mod my_exam_mapper;
pub mod my_exam_planner;
pub mod paper_and_files;
pub mod resume;
pub mod session_access;
pub mod start_guards;
pub mod start_session;
pub mod start_setup;
pub mod submit;
pub mod suspension;
pub mod telemetry;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::{ActivitySessionCloser, SYSTEM_ACTOR_ID};
use crate::modules::exam_packages::{find_package_status, load_paper_sources_for_package};
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleStatus, Sitting, SittingStatus, find_makeups_of, find_schedule_by_id,
};
use crate::modules::exam_sessions::domain::ExamSessionStatus;
use crate::modules::exam_sessions::repo;
use crate::modules::questions::PaperSource;
use crate::state::ExamState;

pub(crate) async fn audit_session_mirror(
    state: &ExamState,
    actor_id: Uuid,
    action: &str,
    session_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: (actor_id != SYSTEM_ACTOR_ID).then(|| actor_id.to_string()),
            action: action.to_owned(),
            resource: "exam_session".to_owned(),
            resource_id: Some(session_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

pub(crate) async fn load_paper_sources_for_schedule(
    pool: &PgPool,
    schedule_id: Uuid,
) -> Result<(ExamSchedule, Vec<PaperSource>), ExamError> {
    let schedule = find_schedule_by_id(pool, schedule_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal ujian tidak ditemukan"))?;
    let package_id = schedule
        .package_id
        .ok_or_else(|| ExamError::not_found("Paket soal tidak ditemukan"))?;
    if find_package_status(pool, package_id).await?.is_none() {
        return Err(ExamError::not_found("Paket soal tidak ditemukan"));
    }
    let sources = load_paper_sources_for_package(pool, package_id).await?;
    Ok((schedule, sources))
}

const fn to_sitting_status(status: ExamSessionStatus) -> SittingStatus {
    match status {
        ExamSessionStatus::InProgress => SittingStatus::InProgress,
        ExamSessionStatus::Submitted => SittingStatus::Submitted,
        ExamSessionStatus::Expired => SittingStatus::Expired,
        ExamSessionStatus::Graded => SittingStatus::Graded,
    }
}

pub(crate) async fn load_sittings_for_student(
    pool: &PgPool,
    original_id: Uuid,
    student_id: Uuid,
    exclude_schedule_id: Option<Uuid>,
) -> Result<Vec<Sitting>, ExamError> {
    let makeups = find_makeups_of(pool, original_id).await?;
    let mut ids = vec![original_id];
    for m in makeups {
        if m.status == ExamScheduleStatus::Scheduled {
            ids.push(m.id);
        }
    }
    if let Some(ex) = exclude_schedule_id {
        ids.retain(|&id| id != ex);
    }
    let found = repo::sessions::list_by_student_and_schedules(pool, student_id, &ids).await?;
    let session_ids: Vec<Uuid> = found.iter().map(|s| s.id).collect();
    let counts = repo::answers::count_answers_by_sessions(pool, &session_ids).await?;
    Ok(found
        .into_iter()
        .map(|s| Sitting {
            status: to_sitting_status(s.status),
            submitted_at: s.submitted_at,
            answer_count: counts.get(&s.id).copied().unwrap_or(0),
        })
        .collect())
}

pub struct ExamSessionsActivityCloser<'a> {
    state: &'a ExamState,
    now: DateTime<Utc>,
}

impl<'a> ExamSessionsActivityCloser<'a> {
    pub const fn new(state: &'a ExamState, now: DateTime<Utc>) -> Self {
        Self { state, now }
    }
}

#[async_trait]
impl ActivitySessionCloser for ExamSessionsActivityCloser<'_> {
    async fn close_activity_sessions(
        &self,
        activity_id: Uuid,
        actor_id: Uuid,
    ) -> Result<usize, ExamError> {
        finalize::close_activity_sessions(self.state, activity_id, actor_id, self.now).await
    }
}
