pub(crate) mod enums;
pub(crate) mod inputs;

use chrono::NaiveDate;
use platform_core::error::AppError;

pub(crate) use enums::{ActivityCategory, ActivityDocType, ActivitySortBy, ActivityStatus};
pub(crate) use inputs::{
    CreateActivityInput, UpdateActivityInput, check_len, require_text, trim_opt,
    validate_date_range,
};

pub(crate) fn resolve_activity_dates(
    current_start: NaiveDate,
    current_end: NaiveDate,
    new_start: Option<NaiveDate>,
    new_end: Option<NaiveDate>,
) -> Result<(NaiveDate, NaiveDate), AppError> {
    let start = new_start.unwrap_or(current_start);
    let end = new_end.unwrap_or(current_end);
    validate_date_range(start, end)?;
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::NaiveDate;
    use platform_core::patch::PatchField;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn valid_activity() -> CreateActivityInput {
        CreateActivityInput {
            title: "  LDKS OSIS 2026  ".to_owned(),
            category: ActivityCategory::Ldks,
            semester_id: None,
            academic_year_label: Some(" 2026/2027 ".to_owned()),
            start_date: NaiveDate::from_ymd_opt(2026, 9, 10).unwrap_or_default(),
            end_date: NaiveDate::from_ymd_opt(2026, 9, 12).unwrap_or_default(),
            location: Some("  Lembang  ".to_owned()),
            pic_user_id: None,
            participant_count: Some(45),
            status: None,
            summary: Some("   ".to_owned()),
        }
    }

    #[test]
    fn create_rejects_end_before_start_negative_participants_and_blank_title() -> TestResult {
        let mut bad_dates = valid_activity();
        bad_dates.end_date = NaiveDate::from_ymd_opt(2026, 9, 9).ok_or("bad date")?;
        assert_eq!(
            bad_dates.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut neg_count = valid_activity();
        neg_count.participant_count = Some(-1);
        assert_eq!(
            neg_count.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut blank_title = valid_activity();
        blank_title.title = "  \t ".to_owned();
        assert_eq!(
            blank_title.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut same_day = valid_activity();
        same_day.end_date = same_day.start_date;
        same_day.participant_count = Some(0);
        let clean = same_day.validate()?;
        assert_eq!(clean.title, "LDKS OSIS 2026");
        assert_eq!(clean.academic_year_label.as_deref(), Some("2026/2027"));
        assert_eq!(clean.location.as_deref(), Some("Lembang"));
        assert!(clean.summary.is_none());
        Ok(())
    }

    #[test]
    fn update_rejects_blank_title_negative_participants_and_invalid_date_range() -> TestResult {
        let blank_title = UpdateActivityInput {
            title: Some("  ".to_owned()),
            ..UpdateActivityInput::default()
        };
        assert_eq!(
            blank_title.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let neg_count = UpdateActivityInput {
            participant_count: PatchField::Set(-5),
            ..UpdateActivityInput::default()
        };
        assert_eq!(
            neg_count.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let d1 = NaiveDate::from_ymd_opt(2026, 9, 10).ok_or("bad date")?;
        let d2 = NaiveDate::from_ymd_opt(2026, 9, 12).ok_or("bad date")?;
        let d0 = NaiveDate::from_ymd_opt(2026, 9, 8).ok_or("bad date")?;
        assert_eq!(
            resolve_activity_dates(d1, d2, None, Some(d0))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            resolve_activity_dates(
                d1,
                d2,
                Some(NaiveDate::from_ymd_opt(2026, 9, 15).ok_or("bad date")?),
                None,
            )
            .err()
            .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn doc_type_and_sort_by_parse_cleanly() -> TestResult {
        assert_eq!(
            ActivityDocType::parse_input("PROPOSAL")?,
            ActivityDocType::Proposal
        );
        assert_eq!(
            ActivityDocType::parse_input("ATTENDANCE_LIST")?,
            ActivityDocType::AttendanceList
        );
        assert_eq!(
            ActivityDocType::parse_input("UNKNOWN")
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let s1: ActivitySortBy = serde_json::from_str("\"START_DATE\"")?;
        let s2: ActivitySortBy = serde_json::from_str("\"startDate\"")?;
        assert_eq!(s1, ActivitySortBy::StartDate);
        assert_eq!(s2, ActivitySortBy::StartDate);
        assert_eq!(
            serde_json::to_string(&ActivitySortBy::StartDate)?,
            "\"START_DATE\""
        );
        Ok(())
    }
}
