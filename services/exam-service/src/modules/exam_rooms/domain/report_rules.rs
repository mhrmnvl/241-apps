use platform_core::error::AppError;

use super::reports::RoomReportStatus;

pub const MAX_INCIDENT_NOTES_LENGTH: usize = 2000;
pub const MAX_ABSENCE_NOTE_LENGTH: usize = 200;
pub const MAX_FIELD_NOTE_CATEGORY_LENGTH: usize = 50;
pub const MAX_FIELD_NOTE_LENGTH: usize = 300;

pub fn report_locked_error() -> AppError {
    AppError::conflict("REPORT_LOCKED")
}

pub fn report_not_submitted_error() -> AppError {
    AppError::conflict("REPORT_NOT_SUBMITTED")
}

pub fn assert_replaceable_status(status: RoomReportStatus) -> Result<(), AppError> {
    match status {
        RoomReportStatus::Submitted => Ok(()),
        RoomReportStatus::Verified => Err(AppError::conflict("REPORT_VERIFIED")),
        RoomReportStatus::Draft => Err(report_not_submitted_error()),
    }
}

pub fn assert_verifiable_status(status: RoomReportStatus) -> Result<(), AppError> {
    if status == RoomReportStatus::Submitted {
        Ok(())
    } else {
        Err(report_not_submitted_error())
    }
}

pub fn validate_incident_notes(notes: &str) -> Result<(), AppError> {
    if notes.chars().count() > MAX_INCIDENT_NOTES_LENGTH {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "incidentNote")
            .with("max", 2000));
    }
    Ok(())
}

pub fn validate_absence_note(note: &str) -> Result<(), AppError> {
    if note.chars().count() > MAX_ABSENCE_NOTE_LENGTH {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "absenceNote")
            .with("max", 200));
    }
    Ok(())
}

pub fn validate_field_note(category: &str, note: &str) -> Result<(), AppError> {
    let cat_len = category.chars().count();
    if !(1..=MAX_FIELD_NOTE_CATEGORY_LENGTH).contains(&cat_len) {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "fieldNoteCategory")
            .with("min", 1)
            .with("max", 50));
    }
    let note_len = note.chars().count();
    if !(1..=MAX_FIELD_NOTE_LENGTH).contains(&note_len) {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "fieldNote")
            .with("min", 1)
            .with("max", 300));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    #[test]
    fn enforces_report_state_transitions_for_replace_and_verify() {
        assert!(assert_replaceable_status(RoomReportStatus::Submitted).is_ok());
        assert_eq!(
            assert_replaceable_status(RoomReportStatus::Draft)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            assert_replaceable_status(RoomReportStatus::Verified)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );

        assert!(assert_verifiable_status(RoomReportStatus::Submitted).is_ok());
        assert_eq!(
            assert_verifiable_status(RoomReportStatus::Draft)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            assert_verifiable_status(RoomReportStatus::Verified)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );
    }

    #[test]
    fn validates_report_text_field_bounds() {
        assert!(validate_incident_notes(&"x".repeat(2000)).is_ok());
        assert!(validate_incident_notes(&"x".repeat(2001)).is_err());

        assert!(validate_absence_note(&"y".repeat(200)).is_ok());
        assert!(validate_absence_note(&"y".repeat(201)).is_err());

        assert!(validate_field_note("PHYSICAL", "Catatan singkat").is_ok());
        assert!(validate_field_note("", "Catatan").is_err());
        assert!(validate_field_note(&"c".repeat(51), "Catatan").is_err());
        assert!(validate_field_note("OTHER", "").is_err());
        assert!(validate_field_note("OTHER", &"n".repeat(301)).is_err());
    }
}
