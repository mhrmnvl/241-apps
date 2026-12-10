use chrono::{DateTime, Utc};

use crate::modules::exam_schedules::ExamLifecycle;

use super::{ExamSessionStatus, MyExamStatus};

pub fn runs_on_past_end(
    lifecycle: ExamLifecycle,
    session_status: Option<ExamSessionStatus>,
    finalize_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> ExamLifecycle {
    if lifecycle == ExamLifecycle::Finished
        && session_status == Some(ExamSessionStatus::InProgress)
        && finalize_at.is_some_and(|fin| now < fin)
    {
        return ExamLifecycle::Open;
    }
    lifecycle
}

pub fn my_exam_status(
    starts_at: DateTime<Utc>,
    session_status: Option<ExamSessionStatus>,
    now: DateTime<Utc>,
    lifecycle: ExamLifecycle,
) -> MyExamStatus {
    if let Some(status) = session_status {
        return if status == ExamSessionStatus::InProgress {
            MyExamStatus::InProgress
        } else {
            MyExamStatus::Finished
        };
    }
    if now < starts_at {
        return MyExamStatus::Upcoming;
    }
    match lifecycle {
        ExamLifecycle::Open => MyExamStatus::Open,
        ExamLifecycle::Upcoming => MyExamStatus::Upcoming,
        ExamLifecycle::Finished => MyExamStatus::Finished,
    }
}

pub const fn status_rank(status: MyExamStatus) -> u8 {
    match status {
        MyExamStatus::InProgress => 0,
        MyExamStatus::Open => 1,
        MyExamStatus::Upcoming => 2,
        MyExamStatus::Finished => 3,
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use uuid::Uuid;

    use crate::modules::exam_activities::{ActivityStatus, ExamDeliveryMode};
    use crate::modules::exam_schedules::{
        ExamScheduleKind, ExamScheduleStatus, OpenableSchedule, schedule_lifecycle,
    };

    use super::*;

    fn ts(h: u32, m: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 2, h, m, 0)
            .single()
            .unwrap_or(DateTime::UNIX_EPOCH)
    }

    #[test]
    fn computes_my_exam_status_and_ranks() {
        assert_eq!(
            my_exam_status(
                ts(2, 0),
                Some(ExamSessionStatus::InProgress),
                ts(3, 0),
                ExamLifecycle::Open
            ),
            MyExamStatus::InProgress
        );
        assert_eq!(
            my_exam_status(
                ts(2, 0),
                Some(ExamSessionStatus::Submitted),
                ts(3, 0),
                ExamLifecycle::Open
            ),
            MyExamStatus::Finished
        );
        assert_eq!(
            my_exam_status(ts(2, 0), None, ts(1, 0), ExamLifecycle::Open),
            MyExamStatus::Upcoming
        );
        assert_eq!(
            my_exam_status(ts(2, 0), None, ts(2, 30), ExamLifecycle::Open),
            MyExamStatus::Open
        );
        assert_eq!(
            my_exam_status(ts(2, 0), None, ts(2, 30), ExamLifecycle::Upcoming),
            MyExamStatus::Upcoming
        );
        assert_eq!(
            my_exam_status(ts(2, 0), None, ts(4, 0), ExamLifecycle::Finished),
            MyExamStatus::Finished
        );
        assert!(status_rank(MyExamStatus::InProgress) < status_rank(MyExamStatus::Open));
        assert!(status_rank(MyExamStatus::Open) < status_rank(MyExamStatus::Upcoming));
        assert!(status_rank(MyExamStatus::Upcoming) < status_rank(MyExamStatus::Finished));
    }

    #[test]
    fn runs_on_past_end_reopens_lifecycle_until_finalize_at() {
        assert_eq!(
            runs_on_past_end(
                ExamLifecycle::Finished,
                Some(ExamSessionStatus::InProgress),
                Some(ts(4, 30)),
                ts(4, 15)
            ),
            ExamLifecycle::Open
        );
        assert_eq!(
            runs_on_past_end(
                ExamLifecycle::Finished,
                Some(ExamSessionStatus::InProgress),
                Some(ts(4, 30)),
                ts(4, 30)
            ),
            ExamLifecycle::Finished
        );
    }

    #[test]
    fn schedule_lifecycle_handles_offline_missing_package_and_makeup() {
        let offline = OpenableSchedule {
            status: ExamScheduleStatus::Scheduled,
            delivery_mode: ExamDeliveryMode::Offline,
            package_id: None,
            kind: ExamScheduleKind::Regular,
            starts_at: ts(2, 0),
            ends_at: ts(4, 0),
        };
        assert_eq!(
            schedule_lifecycle(&offline, Some(ActivityStatus::Scheduled), None, ts(1, 0)),
            ExamLifecycle::Upcoming
        );
        assert_eq!(
            schedule_lifecycle(&offline, Some(ActivityStatus::Scheduled), None, ts(2, 0)),
            ExamLifecycle::Finished
        );

        let no_pkg = OpenableSchedule {
            delivery_mode: ExamDeliveryMode::Online,
            package_id: None,
            ..offline
        };
        assert_eq!(
            schedule_lifecycle(&no_pkg, Some(ActivityStatus::Active), None, ts(3, 0)),
            ExamLifecycle::Upcoming
        );

        let makeup = OpenableSchedule {
            delivery_mode: ExamDeliveryMode::Online,
            package_id: Some(Uuid::from_u128(1)),
            kind: ExamScheduleKind::Makeup,
            ..offline
        };
        assert_eq!(
            schedule_lifecycle(
                &makeup,
                Some(ActivityStatus::Closed),
                Some((ts(0, 0), ts(1, 0))),
                ts(3, 0)
            ),
            ExamLifecycle::Open
        );
    }
}
