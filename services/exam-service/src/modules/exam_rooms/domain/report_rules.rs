use crate::error::ExamError;

use super::reports::RoomReportStatus;

pub const MAX_INCIDENT_NOTES_LENGTH: usize = 2000;
pub const MAX_ABSENCE_NOTE_LENGTH: usize = 200;
pub const MAX_FIELD_NOTE_CATEGORY_LENGTH: usize = 50;
pub const MAX_FIELD_NOTE_LENGTH: usize = 300;

pub fn report_locked_error() -> ExamError {
    ExamError::conflict(
        "REPORT_LOCKED",
        "Berita acara sudah diserahkan dan tidak bisa diubah",
    )
}

pub fn report_not_submitted_error() -> ExamError {
    ExamError::conflict(
        "REPORT_NOT_SUBMITTED",
        "Berita acara belum diserahkan pengawas",
    )
}

pub fn assert_replaceable_status(status: RoomReportStatus) -> Result<(), ExamError> {
    match status {
        RoomReportStatus::Submitted => Ok(()),
        RoomReportStatus::Verified => Err(ExamError::conflict(
            "REPORT_VERIFIED",
            "Berita acara sudah diverifikasi dan berkasnya tidak bisa diganti",
        )),
        RoomReportStatus::Draft => Err(report_not_submitted_error()),
    }
}

pub fn assert_verifiable_status(status: RoomReportStatus) -> Result<(), ExamError> {
    if status == RoomReportStatus::Submitted {
        Ok(())
    } else {
        Err(report_not_submitted_error())
    }
}

pub fn validate_incident_notes(notes: &str) -> Result<(), ExamError> {
    if notes.chars().count() > MAX_INCIDENT_NOTES_LENGTH {
        return Err(ExamError::bad_request(
            "Catatan kejadian maksimal 2000 karakter",
        ));
    }
    Ok(())
}

pub fn validate_absence_note(note: &str) -> Result<(), ExamError> {
    if note.chars().count() > MAX_ABSENCE_NOTE_LENGTH {
        return Err(ExamError::bad_request(
            "Catatan ketidakhadiran maksimal 200 karakter",
        ));
    }
    Ok(())
}

pub fn validate_field_note(category: &str, note: &str) -> Result<(), ExamError> {
    let cat_len = category.chars().count();
    if !(1..=MAX_FIELD_NOTE_CATEGORY_LENGTH).contains(&cat_len) {
        return Err(ExamError::bad_request(
            "Kategori catatan lapangan harus 1 sampai 50 karakter",
        ));
    }
    let note_len = note.chars().count();
    if !(1..=MAX_FIELD_NOTE_LENGTH).contains(&note_len) {
        return Err(ExamError::bad_request(
            "Catatan lapangan harus 1 sampai 300 karakter",
        ));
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
