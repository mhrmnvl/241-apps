use service_kit::error::AppError;

pub(super) fn map_pg_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.code().as_deref() == Some("23505") {
            let constraint = db_err.constraint().unwrap_or_default();
            if constraint.contains("_code") {
                return AppError::conflict("DUPLICATE_ROOM_CODE");
            }
            if constraint.contains("seat_number") {
                return AppError::conflict("SEAT_ALREADY_TAKEN");
            }
            if constraint.contains("student_id") {
                return AppError::conflict("STUDENT_ALREADY_SEATED");
            }
            return AppError::conflict("EXAM_ROOM_CONFLICT");
        }
        if db_err.code().as_deref() == Some("23503") {
            let constraint = db_err.constraint().unwrap_or_default();
            if constraint.contains("event_id") {
                return AppError::not_found("EXAM_EVENT_NOT_FOUND");
            }
            if constraint.contains("room_id") {
                return AppError::not_found("EXAM_ROOM_NOT_FOUND");
            }
        }
    }
    AppError::from(err)
}
