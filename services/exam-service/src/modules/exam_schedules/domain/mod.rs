pub mod eligibility;
pub mod enums;
pub mod openable;
pub mod window;

use jiff::Timestamp;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::exam_activities::ExamDeliveryMode;
use crate::shared::access_code::{ActivityTokenMode, CodeScope, CodeScopeSource, code_scope_of};
use crate::shared::policy::ExamType;

pub use eligibility::{
    Eligibility, Sitting, SittingOutcome, assess_makeup_eligibility, refusal_message,
    sitting_outcome,
};
pub use enums::{
    ExamScheduleKind, ExamScheduleStatus, MakeupReason, MakeupRefusal, ParticipantStatus,
    SittingStatus,
};
pub use openable::{
    ExamLifecycle, OpenableSchedule, assert_openable, assert_uses_token, exam_lifecycle,
    lifecycle_window, schedule_lifecycle,
};
pub use window::{
    CANCELLED_MESSAGE, EXTEND_ONLY_MESSAGE, MAX_DURATION_MINUTES, MAX_WINDOW_DAYS, ScheduleWindow,
    assert_post_session_patch_allowed, assert_window_not_past, validate_min_submit_minutes,
    validate_schedule_window,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ExamSchedule {
    pub id: Uuid,
    pub delivery_mode: ExamDeliveryMode,
    pub package_id: Option<Uuid>,
    pub package_title: Option<String>,
    pub subject_id: Option<Uuid>,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub duration_minutes: i32,
    pub exam_type: ExamType,
    pub kind: ExamScheduleKind,
    pub makeup_of_id: Option<Uuid>,
    pub token_rotation: i32,
    pub activity_id: Option<Uuid>,
    pub activity_token_rotation: Option<i32>,
    pub activity_token_mode: Option<ActivityTokenMode>,
    pub activity_policy: Option<Value>,
    pub min_submit_minutes: i32,
    pub status: ExamScheduleStatus,
    pub created_by_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExamScheduleView {
    pub schedule: ExamSchedule,
    pub classroom_name: Option<String>,
    pub has_sessions: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleParticipant {
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub reason: MakeupReason,
    pub note: Option<String>,
    pub added_by_id: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewParticipant {
    pub student_id: Uuid,
    pub reason: MakeupReason,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessCodeResult {
    pub access_code: String,
    pub rotation: i32,
    pub expires_at: Timestamp,
    pub slot_index: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsenteeRow {
    pub student_id: Uuid,
    pub name: Option<String>,
    pub nis: Option<String>,
    pub eligibility: Eligibility,
    pub reported_reason: Option<MakeupReason>,
    pub reported_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipantRow {
    pub student_id: Uuid,
    pub name: Option<String>,
    pub nis: Option<String>,
    pub reason: MakeupReason,
    pub note: Option<String>,
    pub status: ParticipantStatus,
}

pub fn code_scope_of_schedule(schedule: &ExamSchedule, now: Timestamp) -> CodeScope {
    code_scope_of(
        &CodeScopeSource {
            id: schedule.id,
            token_rotation: schedule.token_rotation,
            activity_id: schedule.activity_id,
            activity_token_rotation: schedule.activity_token_rotation,
            activity_token_mode: schedule.activity_token_mode,
        },
        now,
    )
}

#[cfg(test)]
mod tests {

    use crate::shared::access_code::STATIC_SLOT_ORIGIN;

    use super::*;

    fn ts(year: i16, month: i8, day: i8, hour: i8, min: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(
                jiff::civil::Date::new(year, month, day)
                    .unwrap_or(jiff::civil::Date::MIN)
                    .at(hour, min, 0, 0),
            )
            .unwrap_or_else(|_| Timestamp::now())
    }

    fn sample_schedule() -> ExamSchedule {
        let now = ts(2026, 11, 2, 10, 0);
        ExamSchedule {
            id: Uuid::from_u128(10),
            delivery_mode: ExamDeliveryMode::Online,
            package_id: Some(Uuid::from_u128(20)),
            package_title: Some("UTS".to_owned()),
            subject_id: Some(Uuid::from_u128(30)),
            classroom_id: Uuid::from_u128(40),
            semester_id: Uuid::from_u128(50),
            event_id: None,
            event_name: None,
            starts_at: ts(2026, 11, 2, 1, 0),
            ends_at: ts(2026, 11, 2, 4, 0),
            duration_minutes: 90,
            exam_type: ExamType::Daily,
            kind: ExamScheduleKind::Regular,
            makeup_of_id: None,
            token_rotation: 3,
            activity_id: None,
            activity_token_rotation: None,
            activity_token_mode: None,
            activity_policy: None,
            min_submit_minutes: 0,
            status: ExamScheduleStatus::Scheduled,
            created_by_id: Uuid::from_u128(60),
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn code_scope_handles_standalone_rotating_and_static_activity() {
        let now = ts(2026, 11, 2, 10, 0);
        let standalone = sample_schedule();
        let cs = code_scope_of_schedule(&standalone, now);
        assert_eq!(cs.scope, standalone.id.to_string());
        assert_eq!(cs.rotation, 3);
        assert_eq!(cs.at, now);
        assert!(cs.allow_previous_slot_grace);

        let act_id = Uuid::from_u128(99);
        let rotating = ExamSchedule {
            activity_id: Some(act_id),
            activity_token_rotation: Some(4),
            activity_token_mode: Some(ActivityTokenMode::Rotating),
            ..standalone.clone()
        };
        let cs_rot = code_scope_of_schedule(&rotating, now);
        assert_eq!(cs_rot.scope, format!("activity:{act_id}"));
        assert_eq!(cs_rot.rotation, 4);
        assert_eq!(cs_rot.at, now);
        assert!(cs_rot.allow_previous_slot_grace);

        let static_sched = ExamSchedule {
            activity_id: Some(act_id),
            activity_token_rotation: Some(7),
            activity_token_mode: Some(ActivityTokenMode::Static),
            ..standalone
        };
        let cs_static = code_scope_of_schedule(&static_sched, now);
        assert_eq!(cs_static.scope, format!("activity:{act_id}"));
        assert_eq!(cs_static.rotation, 7);
        assert_eq!(cs_static.at, STATIC_SLOT_ORIGIN);
        assert!(!cs_static.allow_previous_slot_grace);
    }
}
