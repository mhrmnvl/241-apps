use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::letters::domain::details_validation::{
    validate_other_variants, validate_summons_or_warning,
};
use crate::modules::letters::domain::types::LetterType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LetterDetailsDto {
    #[serde(rename_all = "camelCase")]
    ParentSummons {
        meeting_date: NaiveDate,
        meeting_day: Option<String>,
        meeting_time: String,
        meeting_place: String,
        purpose: String,
    },
    #[serde(rename_all = "camelCase")]
    WarningLetter {
        warning_level: i16,
        ethics_article: String,
        ethics_description: String,
        escalation_note: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    StatementLetter {
        ethics_article: String,
        ethics_description: String,
        commitments: Vec<String>,
        consequence_note: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Dispensation {
        activity_name: String,
        start_date: NaiveDate,
        end_date: NaiveDate,
        start_time: Option<String>,
        end_time: Option<String>,
        reason: String,
        role_in_activity: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    AttendanceNotice {
        period_label: String,
        academic_year_label: String,
        attendance_percent: i32,
        sick_days: i32,
        excused_days: i32,
        absent_days: i32,
    },
}

impl LetterDetailsDto {
    pub(crate) fn letter_type(&self) -> LetterType {
        match self {
            Self::ParentSummons { .. } => LetterType::ParentSummons,
            Self::WarningLetter { .. } => LetterType::WarningLetter,
            Self::StatementLetter { .. } => LetterType::StatementLetter,
            Self::Dispensation { .. } => LetterType::Dispensation,
            Self::AttendanceNotice { .. } => LetterType::AttendanceNotice,
        }
    }

    pub(crate) fn validate(
        self,
        expected_type: LetterType,
    ) -> Result<(Self, Option<i16>), AppError> {
        if self.letter_type() != expected_type {
            return Err(AppError::bad_request_code(
                "LETTER_DETAILS_TYPE_MISMATCH",
                "Tipe detail surat tidak sesuai dengan jenis surat",
            ));
        }
        match expected_type {
            LetterType::ParentSummons | LetterType::WarningLetter => {
                validate_summons_or_warning(self)
            }
            LetterType::StatementLetter
            | LetterType::Dispensation
            | LetterType::AttendanceNotice => Ok((validate_other_variants(self)?, None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_summons_warning_and_statement_details() -> TestResult {
        let meeting_date = NaiveDate::from_ymd_opt(2026, 8, 17).ok_or("bad date")?;
        let (ps, wl) = LetterDetailsDto::ParentSummons {
            meeting_date,
            meeting_day: Some("   ".to_owned()),
            meeting_time: " 09.00 WIB ".to_owned(),
            meeting_place: " Ruang BK ".to_owned(),
            purpose: " Pembinaan kedisiplinan ".to_owned(),
        }
        .validate(LetterType::ParentSummons)?;
        assert!(wl.is_none());
        match ps {
            LetterDetailsDto::ParentSummons {
                meeting_day,
                meeting_time,
                ..
            } => {
                assert_eq!(meeting_day.as_deref(), Some("Senin"));
                assert_eq!(meeting_time, "09.00 WIB");
            }
            _ => return Err("unexpected variant".into()),
        }
        let (_, sp3) = LetterDetailsDto::WarningLetter {
            warning_level: 3,
            ethics_article: " Pasal 8 ayat 9 ".to_owned(),
            ethics_description: " Pelanggaran berat berulang ".to_owned(),
            escalation_note: None,
        }
        .validate(LetterType::WarningLetter)?;
        assert_eq!(sp3, Some(3));
        let (stmt, _) = LetterDetailsDto::StatementLetter {
            ethics_article: "Pasal 5".to_owned(),
            ethics_description: "Ketertiban".to_owned(),
            commitments: vec![" Hadir tepat waktu ".to_owned()],
            consequence_note: None,
        }
        .validate(LetterType::StatementLetter)?;
        assert!(matches!(stmt, LetterDetailsDto::StatementLetter { .. }));
        Ok(())
    }

    #[test]
    fn validates_dispensation_and_attendance_details() -> TestResult {
        let d1 = NaiveDate::from_ymd_opt(2026, 9, 1).ok_or("bad date")?;
        let d2 = NaiveDate::from_ymd_opt(2026, 9, 2).ok_or("bad date")?;
        let (disp, _) = LetterDetailsDto::Dispensation {
            activity_name: " Lomba Pidato ".to_owned(),
            start_date: d1,
            end_date: d2,
            start_time: Some("07:00".to_owned()),
            end_time: Some("16:00".to_owned()),
            reason: " Mewakili madrasah ".to_owned(),
            role_in_activity: Some(" Peserta ".to_owned()),
        }
        .validate(LetterType::Dispensation)?;
        assert!(matches!(disp, LetterDetailsDto::Dispensation { .. }));
        let (att, _) = LetterDetailsDto::AttendanceNotice {
            period_label: " Juli-September 2026 ".to_owned(),
            academic_year_label: " 2026/2027 ".to_owned(),
            attendance_percent: 82,
            sick_days: 1,
            excused_days: 2,
            absent_days: 3,
        }
        .validate(LetterType::AttendanceNotice)?;
        assert!(matches!(att, LetterDetailsDto::AttendanceNotice { .. }));
        Ok(())
    }

    #[test]
    fn rejects_invalid_dispensation_and_statement_details() -> TestResult {
        let d1 = NaiveDate::from_ymd_opt(2026, 9, 5).ok_or("bad date")?;
        let d0 = NaiveDate::from_ymd_opt(2026, 9, 4).ok_or("bad date")?;
        let bad_dates = LetterDetailsDto::Dispensation {
            activity_name: "LDKS".to_owned(),
            start_date: d1,
            end_date: d0,
            start_time: None,
            end_time: None,
            reason: "Kegiatan".to_owned(),
            role_in_activity: None,
        }
        .validate(LetterType::Dispensation)
        .err()
        .map(|e| e.status_code());
        assert_eq!(bad_dates, Some(StatusCode::BAD_REQUEST));
        let empty_commitments = LetterDetailsDto::StatementLetter {
            ethics_article: "Pasal 1".to_owned(),
            ethics_description: "Desc".to_owned(),
            commitments: Vec::new(),
            consequence_note: None,
        }
        .validate(LetterType::StatementLetter)
        .err()
        .map(|e| e.status_code());
        assert_eq!(empty_commitments, Some(StatusCode::BAD_REQUEST));
        Ok(())
    }

    #[test]
    fn rejects_invalid_warning_attendance_and_type_mismatches() {
        let bad_warning_level = LetterDetailsDto::WarningLetter {
            warning_level: 4,
            ethics_article: "Pasal 1".to_owned(),
            ethics_description: "Desc".to_owned(),
            escalation_note: None,
        }
        .validate(LetterType::WarningLetter)
        .err()
        .map(|e| e.status_code());
        assert_eq!(bad_warning_level, Some(StatusCode::BAD_REQUEST));
        let bad_attendance = LetterDetailsDto::AttendanceNotice {
            period_label: "Juli".to_owned(),
            academic_year_label: "2026/2027".to_owned(),
            attendance_percent: 101,
            sick_days: 0,
            excused_days: 0,
            absent_days: 0,
        }
        .validate(LetterType::AttendanceNotice)
        .err()
        .map(|e| e.status_code());
        assert_eq!(bad_attendance, Some(StatusCode::BAD_REQUEST));
        let mismatch = LetterDetailsDto::WarningLetter {
            warning_level: 1,
            ethics_article: "Pasal 1".to_owned(),
            ethics_description: "Desc".to_owned(),
            escalation_note: None,
        }
        .validate(LetterType::ParentSummons)
        .err()
        .map(|e| e.status_code());
        assert_eq!(mismatch, Some(StatusCode::BAD_REQUEST));
    }
}
