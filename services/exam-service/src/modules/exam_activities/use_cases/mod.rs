mod advance;
mod create;
mod mutations;
mod presets;
mod read;
mod readiness;
mod readiness_rooms;
mod schedules;

use std::collections::HashSet;
use std::sync::Arc;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{ActivityStatus, AutoStatusReason, ExamActivity};
use crate::modules::exam_activities::repo;
use crate::platform::academic::AcademicLookupPort;
use crate::shared::schedule_scope::{ActivityScopeTarget, ScheduleScope};
use crate::state::ExamState;

pub use advance::{advance_activity_statuses, advance_activity_statuses_with_closer};
pub(crate) use create::create_activity;
pub use mutations::update_activity_status_with_closer;
pub(crate) use mutations::{
    rotate_token, update_activity_status, update_auto_status, update_policy,
};
pub(crate) use presets::{list_presets, update_preset};
pub(crate) use read::{find_one_activity, issue_participant_numbers, list_named_activities};
pub(crate) use readiness::get_activity_readiness;
pub(crate) use schedules::{assign_classrooms, attach_package};

pub async fn find_activity_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamActivity>, ExamError> {
    repo::read::find_by_id(pool, id).await
}

pub async fn find_activities_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ExamActivity>, ExamError> {
    repo::read::find_by_ids(pool, ids).await
}

pub async fn update_status_if_cas(
    pool: &PgPool,
    id: Uuid,
    expected: ActivityStatus,
    next: ActivityStatus,
    actor_id: Uuid,
    reason: AutoStatusReason,
) -> Result<bool, ExamError> {
    repo::advance::update_status_if(pool, id, expected, next, actor_id, reason, false).await
}

pub async fn update_status_if_idle_cas(
    pool: &PgPool,
    id: Uuid,
    expected: ActivityStatus,
    next: ActivityStatus,
    actor_id: Uuid,
    reason: AutoStatusReason,
) -> Result<bool, ExamError> {
    repo::advance::update_status_if(pool, id, expected, next, actor_id, reason, true).await
}

pub(super) fn scope_for(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<ScheduleScope, ExamError> {
    ScheduleScope::for_user(Arc::clone(&state.hr), Arc::clone(&state.academic), user)
}

pub(super) fn scope_target(
    activity: &ExamActivity,
    classroom_ids: Option<Vec<Uuid>>,
) -> ActivityScopeTarget {
    ActivityScopeTarget {
        exam_type: activity.exam_type,
        semester_id: activity.semester_id,
        grade_id: activity.grade_id,
        subject_id: activity.subject_id,
        created_by_id: Some(activity.created_by_id),
        classroom_ids,
    }
}

pub(super) async fn assert_classrooms_in_grade(
    academic: &dyn AcademicLookupPort,
    grade_id: Uuid,
    classroom_ids: &[Uuid],
) -> Result<(), ExamError> {
    let unique: Vec<Uuid> = classroom_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let valid_ids: HashSet<Uuid> = academic
        .classrooms_by_ids(&unique)
        .await?
        .into_iter()
        .filter(|room| room.grade_id == grade_id)
        .map(|room| room.id)
        .collect();
    if !unique.iter().all(|id| valid_ids.contains(id)) {
        return Err(ExamError::bad_request(
            "Kelas tidak ditemukan atau bukan tingkat kegiatan ini",
        ));
    }
    Ok(())
}

pub(super) async fn audit_activity_mirror(
    state: &ExamState,
    user_id: Option<Uuid>,
    action: &str,
    activity_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: user_id.map(|id| id.to_string()),
            action: action.to_owned(),
            resource: "exam_activity".to_owned(),
            resource_id: Some(activity_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

pub(super) async fn audit_preset_mirror(
    state: &ExamState,
    actor_id: Uuid,
    preset_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "exam.policy_preset.update".to_owned(),
            resource: "exam_policy_preset".to_owned(),
            resource_id: Some(preset_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
