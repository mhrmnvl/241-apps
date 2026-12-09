pub(crate) mod case_inputs;
pub(crate) mod enums;
pub(crate) mod session_inputs;

use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;

pub(crate) use case_inputs::{CreateCaseInput, SyncCaseIncidentsInput, UpdateCaseInput};
pub(crate) use enums::{CaseCategory, CaseSortBy, CaseSource, CaseStatus, SessionMethod};
pub(crate) use session_inputs::{CreateSessionInput, UpdateSessionInput};

pub(crate) fn format_case_number(year: i32, sequence: i32) -> String {
    format!("BK-{year:04}-{sequence:04}")
}

pub(crate) fn resolve_closed_on_on_create(
    status: CaseStatus,
    requested_closed_on: Option<NaiveDate>,
    today: NaiveDate,
) -> Option<NaiveDate> {
    if requested_closed_on.is_some() {
        return requested_closed_on;
    }
    status.is_closed_state().then_some(today)
}

pub(crate) fn resolve_closed_on_patch(
    current_status: CaseStatus,
    current_closed_on: Option<NaiveDate>,
    new_status: Option<CaseStatus>,
    requested_closed_on: PatchField<NaiveDate>,
    today: NaiveDate,
) -> PatchField<NaiveDate> {
    if requested_closed_on.is_changed() {
        return requested_closed_on;
    }
    let Some(target) = new_status else {
        return PatchField::Unchanged;
    };
    if target.is_closed_state() {
        if !current_status.is_closed_state() || current_closed_on.is_none() {
            return PatchField::Set(today);
        }
        return PatchField::Unchanged;
    }
    if current_status.is_closed_state() || current_closed_on.is_some() {
        return PatchField::Clear;
    }
    PatchField::Unchanged
}

pub(super) fn check_len(value: &str, label: &str, max_chars: usize) -> Result<(), AppError> {
    if value.chars().count() > max_chars {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_chars} karakter"
        )));
    }
    Ok(())
}

pub(super) fn require_text(
    raw: &str,
    label: &str,
    max_chars: Option<usize>,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if let Some(limit) = max_chars {
        check_len(trimmed, label, limit)?;
    }
    Ok(trimmed.to_owned())
}

pub(super) fn trim_opt(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

pub(super) fn validate_hh_mm(raw: &str) -> Result<String, AppError> {
    let t = raw.trim();
    let ok = t.split_once(':').is_some_and(|(h, m)| {
        h.len() == 2
            && m.len() == 2
            && h.bytes().all(|b| b.is_ascii_digit())
            && m.bytes().all(|b| b.is_ascii_digit())
            && h.parse::<u8>().is_ok_and(|v| v <= 23)
            && m.parse::<u8>().is_ok_and(|v| v <= 59)
    });
    ok.then(|| t.to_owned())
        .ok_or_else(|| AppError::bad_request("Format waktu harus HH:mm (00:00 sampai 23:59)"))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::NaiveDate;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn sample_case() -> CreateCaseInput {
        CreateCaseInput {
            student_id: Uuid::new_v4(),
            semester_id: None,
            category: CaseCategory::Discipline,
            source: CaseSource::HomeroomReferral,
            title: "  Sering terlambat apel  ".to_owned(),
            summary: Some("  Perlu pendampingan disiplin  ".to_owned()),
            status: None,
            assigned_counselor_user_id: None,
            opened_on: NaiveDate::from_ymd_opt(2026, 8, 12),
            closed_on: None,
            incident_ids: None,
        }
    }

    fn sample_session() -> CreateSessionInput {
        CreateSessionInput {
            session_date: NaiveDate::from_ymd_opt(2026, 8, 13).unwrap_or_default(),
            session_time: Some(" 09:30 ".to_owned()),
            method: SessionMethod::Individual,
            location: Some(" Ruang BK ".to_owned()),
            attendees_summary: Some(" Santri ".to_owned()),
            confidential_notes: "  Catatan rahasia sesi konseling  ".to_owned(),
            assessment: Some("  Perlu kontrol jam tidur  ".to_owned()),
            action_plan: Some("  Kontrak perilaku 2 minggu  ".to_owned()),
            next_follow_up_date: NaiveDate::from_ymd_opt(2026, 8, 27),
            counselor_user_id: None,
        }
    }

    #[test]
    fn format_case_number_pads_year_and_sequence() {
        assert_eq!(format_case_number(2026, 7), "BK-2026-0007");
        assert_eq!(format_case_number(2026, 12345), "BK-2026-12345");
    }

    #[test]
    fn create_case_rejects_blank_title_and_trims_valid_input() -> TestResult {
        let mut blank = sample_case();
        blank.title = "   \t ".to_owned();
        assert_eq!(
            blank.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut too_long = sample_case();
        too_long.title = "a".repeat(201);
        assert_eq!(
            too_long.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let valid = sample_case().validate()?;
        assert_eq!(valid.title, "Sering terlambat apel");
        assert_eq!(
            valid.summary.as_deref(),
            Some("Perlu pendampingan disiplin")
        );
        Ok(())
    }

    #[test]
    fn update_case_rejects_blank_title_and_normalizes_summary() -> TestResult {
        let blank = UpdateCaseInput {
            title: Some("  ".to_owned()),
            ..UpdateCaseInput::default()
        };
        assert_eq!(
            blank.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let cleared = UpdateCaseInput {
            title: Some(" Judul Baru ".to_owned()),
            summary: PatchField::Set("   ".to_owned()),
            ..UpdateCaseInput::default()
        }
        .validate()?;
        assert_eq!(cleared.title.as_deref(), Some("Judul Baru"));
        assert_eq!(cleared.summary, PatchField::Clear);
        Ok(())
    }

    #[test]
    fn session_validation_rejects_blank_notes_and_invalid_time() -> TestResult {
        let mut blank_notes = sample_session();
        blank_notes.confidential_notes = "  \n ".to_owned();
        assert_eq!(
            blank_notes.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        for invalid_time in ["25:00", "9:30", "12:60", "ab:cd"] {
            let mut bad_time = sample_session();
            bad_time.session_time = Some(invalid_time.to_owned());
            assert_eq!(
                bad_time.validate().err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }

        let valid = sample_session().validate()?;
        assert_eq!(valid.session_time.as_deref(), Some("09:30"));
        assert_eq!(valid.location.as_deref(), Some("Ruang BK"));
        assert_eq!(valid.confidential_notes, "Catatan rahasia sesi konseling");

        let blank_time_becomes_none = CreateSessionInput {
            session_time: Some("   ".to_owned()),
            ..sample_session()
        }
        .validate()?;
        assert!(blank_time_becomes_none.session_time.is_none());

        let update_blank_notes = UpdateSessionInput {
            confidential_notes: Some("  ".to_owned()),
            ..UpdateSessionInput::default()
        };
        assert_eq!(
            update_blank_notes.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let update_bad_time = UpdateSessionInput {
            session_time: PatchField::Set("24:00".to_owned()),
            ..UpdateSessionInput::default()
        };
        assert_eq!(
            update_bad_time.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn closed_on_on_create_sets_for_resolved_or_closed() -> TestResult {
        let today = NaiveDate::from_ymd_opt(2026, 8, 20).ok_or("bad date")?;
        let earlier = NaiveDate::from_ymd_opt(2026, 8, 10).ok_or("bad date")?;
        assert_eq!(
            resolve_closed_on_on_create(CaseStatus::Resolved, None, today),
            Some(today)
        );
        assert_eq!(
            resolve_closed_on_on_create(CaseStatus::Closed, Some(earlier), today),
            Some(earlier)
        );
        assert_eq!(
            resolve_closed_on_on_create(CaseStatus::Open, None, today),
            None
        );
        Ok(())
    }

    #[test]
    fn closed_on_auto_sets_on_resolve_or_close() -> TestResult {
        let today = NaiveDate::from_ymd_opt(2026, 8, 20).ok_or("bad date")?;
        let earlier = NaiveDate::from_ymd_opt(2026, 8, 10).ok_or("bad date")?;
        assert_eq!(
            resolve_closed_on_patch(
                CaseStatus::InProgress,
                None,
                Some(CaseStatus::Resolved),
                PatchField::Unchanged,
                today,
            ),
            PatchField::Set(today)
        );
        assert_eq!(
            resolve_closed_on_patch(
                CaseStatus::Open,
                None,
                Some(CaseStatus::Closed),
                PatchField::Unchanged,
                today,
            ),
            PatchField::Set(today)
        );
        assert_eq!(
            resolve_closed_on_patch(
                CaseStatus::Resolved,
                Some(earlier),
                Some(CaseStatus::Closed),
                PatchField::Unchanged,
                today,
            ),
            PatchField::Unchanged
        );
        assert_eq!(
            resolve_closed_on_patch(
                CaseStatus::Open,
                None,
                Some(CaseStatus::Resolved),
                PatchField::Set(earlier),
                today,
            ),
            PatchField::Set(earlier)
        );
        Ok(())
    }

    #[test]
    fn closed_on_auto_clears_on_reopen() -> TestResult {
        let today = NaiveDate::from_ymd_opt(2026, 8, 20).ok_or("bad date")?;
        let earlier = NaiveDate::from_ymd_opt(2026, 8, 10).ok_or("bad date")?;
        assert_eq!(
            resolve_closed_on_patch(
                CaseStatus::Resolved,
                Some(earlier),
                Some(CaseStatus::Open),
                PatchField::Unchanged,
                today,
            ),
            PatchField::Clear
        );
        assert_eq!(
            resolve_closed_on_patch(
                CaseStatus::Closed,
                Some(earlier),
                Some(CaseStatus::Monitoring),
                PatchField::Unchanged,
                today,
            ),
            PatchField::Clear
        );
        Ok(())
    }

    #[test]
    fn sort_by_supports_screaming_and_camel_case() -> TestResult {
        let screaming: CaseSortBy = serde_json::from_str("\"CASE_NUMBER\"")?;
        let camel: CaseSortBy = serde_json::from_str("\"caseNumber\"")?;
        assert_eq!(screaming, CaseSortBy::CaseNumber);
        assert_eq!(camel, CaseSortBy::CaseNumber);
        assert_eq!(
            serde_json::to_string(&CaseSortBy::OpenedOn)?,
            "\"OPENED_ON\""
        );
        Ok(())
    }
}
