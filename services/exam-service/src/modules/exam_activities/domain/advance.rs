use platform_core::error::AppError;
use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use uuid::Uuid;


use super::{ActivityStatus, ExamActivity, ExamDeliveryMode};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdvanceResult {
    pub opened: Vec<Uuid>,
    pub closed: Vec<Uuid>,
    pub blocked: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvanceDecision {
    Noop,
    TryAutoOpen,
    AutoClose,
}

#[async_trait]
pub trait ActivitySessionCloser: Send + Sync {
    async fn close_activity_sessions(
        &self,
        activity_id: Uuid,
        actor_id: Uuid,
    ) -> Result<usize, AppError>;
}

pub struct NoopActivitySessionCloser;

#[async_trait]
impl ActivitySessionCloser for NoopActivitySessionCloser {
    async fn close_activity_sessions(
        &self,
        _activity_id: Uuid,
        _actor_id: Uuid,
    ) -> Result<usize, AppError> {
        Ok(0)
    }
}

pub fn decide_advance(activity: &ExamActivity, now: Timestamp) -> AdvanceDecision {
    if !activity.auto_status {
        return AdvanceDecision::Noop;
    }
    let open_at = activity.starts_at
        - SignedDuration::from_mins(i64::from(activity.policy.auto_open_lead_minutes));
    let close_at = activity.ends_at
        + SignedDuration::from_mins(i64::from(activity.policy.auto_close_grace_minutes));
    match activity.status {
        ActivityStatus::Scheduled => {
            if now >= close_at {
                AdvanceDecision::AutoClose
            } else if activity.delivery_mode == ExamDeliveryMode::Online
                && now >= open_at
                && now < activity.ends_at
            {
                AdvanceDecision::TryAutoOpen
            } else {
                AdvanceDecision::Noop
            }
        }
        ActivityStatus::Active if now >= close_at => AdvanceDecision::AutoClose,
        ActivityStatus::Draft | ActivityStatus::Active | ActivityStatus::Closed => {
            AdvanceDecision::Noop
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::{SignedDuration, Timestamp};

    use crate::modules::exam_activities::domain::{
        ActivityStatus, ActivityTokenMode, ExamDeliveryMode, ExamOfflineKind,
    };
    use crate::shared::policy::{ExamType, default_policy};

    use super::*;

    fn starts() -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(jiff::civil::date(2026, 11, 10).at(1, 0, 0, 0))
            .unwrap_or_else(|_| Timestamp::now())
    }

    fn ends() -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(jiff::civil::date(2026, 11, 10).at(3, 0, 0, 0))
            .unwrap_or_else(|_| Timestamp::now())
    }

    fn sample(status: ActivityStatus, delivery_mode: ExamDeliveryMode) -> ExamActivity {
        let mut policy = default_policy(ExamType::Daily);
        policy.auto_open_lead_minutes = 5;
        policy.auto_close_grace_minutes = 15;
        ExamActivity {
            id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
            event_id: None,
            grade_id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
            package_id: (delivery_mode == ExamDeliveryMode::Online).then(Uuid::new_v4),
            exam_type: ExamType::Daily,
            token_mode: ActivityTokenMode::Rotating,
            token_rotation: 0,
            preset_id: None,
            policy,
            starts_at: starts(),
            ends_at: ends(),
            duration_minutes: 90,
            delivery_mode,
            offline_kind: (delivery_mode == ExamDeliveryMode::Offline)
                .then_some(ExamOfflineKind::Written),
            max_score: 100.0,
            auto_status: true,
            status,
            created_by_id: Uuid::new_v4(),
        }
    }

    #[test]
    fn evaluates_open_lead_and_close_grace_windows() {
        let sched = sample(ActivityStatus::Scheduled, ExamDeliveryMode::Online);
        assert_eq!(
            decide_advance(&sched, starts() - SignedDuration::from_mins(6)),
            AdvanceDecision::Noop
        );
        assert_eq!(
            decide_advance(&sched, starts() - SignedDuration::from_mins(5)),
            AdvanceDecision::TryAutoOpen
        );
        assert_eq!(decide_advance(&sched, ends()), AdvanceDecision::Noop);
        assert_eq!(
            decide_advance(&sched, ends() + SignedDuration::from_mins(14)),
            AdvanceDecision::Noop
        );
        assert_eq!(
            decide_advance(&sched, ends() + SignedDuration::from_mins(15)),
            AdvanceDecision::AutoClose
        );

        let active = sample(ActivityStatus::Active, ExamDeliveryMode::Online);
        assert_eq!(
            decide_advance(&active, ends() + SignedDuration::from_mins(14)),
            AdvanceDecision::Noop
        );
        assert_eq!(
            decide_advance(&active, ends() + SignedDuration::from_mins(15)),
            AdvanceDecision::AutoClose
        );
    }

    #[test]
    fn respects_offline_manual_draft_and_closed_rules() {
        let offline_sched = sample(ActivityStatus::Scheduled, ExamDeliveryMode::Offline);
        assert_eq!(
            decide_advance(&offline_sched, starts()),
            AdvanceDecision::Noop
        );
        assert_eq!(
            decide_advance(&offline_sched, ends() + SignedDuration::from_mins(15)),
            AdvanceDecision::AutoClose
        );

        let mut manual = sample(ActivityStatus::Scheduled, ExamDeliveryMode::Online);
        manual.auto_status = false;
        assert_eq!(
            decide_advance(&manual, ends() + SignedDuration::from_mins(60)),
            AdvanceDecision::Noop
        );

        let draft = sample(ActivityStatus::Draft, ExamDeliveryMode::Online);
        let closed = sample(ActivityStatus::Closed, ExamDeliveryMode::Online);
        assert_eq!(
            decide_advance(&draft, ends() + SignedDuration::from_mins(60)),
            AdvanceDecision::Noop
        );
        assert_eq!(
            decide_advance(&closed, ends() + SignedDuration::from_mins(60)),
            AdvanceDecision::Noop
        );
    }
}
