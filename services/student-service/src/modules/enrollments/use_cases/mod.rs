pub(crate) mod bulk_create;
pub(crate) mod bulk_transfer;
pub(crate) mod delete;
pub(crate) mod drop_student;
pub(crate) mod enrich;
pub(crate) mod ensure;
pub(crate) mod get;
pub(crate) mod internal;
pub(crate) mod list;
pub(crate) mod place;
pub(crate) mod rollover;
pub(crate) mod transfer;

use uuid::Uuid;

pub(crate) struct CapacityRetry {
    pub semester_id: Uuid,
    pub need_capacity: bool,
}

pub(crate) fn capacity_retry_needed(
    has_seats: bool,
    lock_semester: Option<Uuid>,
    actual_semester: Uuid,
) -> Option<CapacityRetry> {
    if has_seats && lock_semester == Some(actual_semester) {
        return None;
    }
    Some(CapacityRetry {
        semester_id: actual_semester,
        need_capacity: !has_seats,
    })
}
