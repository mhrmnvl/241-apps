use jiff::Timestamp;
use service_kit::error::AppError;

use crate::shared::visibility::ContentStatus;

pub(crate) struct PublishSchedule {
    pub status: ContentStatus,
    pub published_at: Timestamp,
    pub scheduled_at: Option<Timestamp>,
}

pub(crate) fn validate_schedule_time(
    scheduled_at: Option<Timestamp>,
    now: Timestamp,
) -> Result<PublishSchedule, AppError> {
    match scheduled_at {
        Some(target) => {
            if target <= now {
                return Err(AppError::bad_request("PUBLISH_TIME_IN_PAST"));
            }
            Ok(PublishSchedule {
                status: ContentStatus::Scheduled,
                published_at: target,
                scheduled_at: Some(target),
            })
        }
        None => Ok(PublishSchedule {
            status: ContentStatus::Published,
            published_at: now,
            scheduled_at: None,
        }),
    }
}
