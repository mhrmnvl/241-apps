mod ordering;
mod policy;

use std::str::FromStr;

use jiff::Timestamp;
use platform_core::error::{AppError, Refusal};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::ExamOfflineKind;
use crate::shared::policy::ExamType;

pub use ordering::compare_roster_rows;
pub use policy::{
    OFFLINE_IMPORT_MAX_BYTES, OFFLINE_IMPORT_MAX_ROWS, OFFLINE_NOTE_MAX, OFFLINE_PUBLISH_BATCH,
    OFFLINE_PUBLISH_MAX_ROUNDS, PublicationEdit, SCORE_SHEET_ABSENT, SCORE_SHEET_HEADERS,
    SCORE_SHEET_MIME, SCORE_SHEET_NAME, as_sheet_text, from_sheet_text, offline_kind_label,
    offline_score_problem, offline_state_of, publication_after_edit, score_sheet_filename,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OfflinePublicationStatus {
    Pending,
    Sent,
    Failed,
}

impl OfflinePublicationStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Sent => "SENT",
            Self::Failed => "FAILED",
        }
    }
}

impl FromStr for OfflinePublicationStatus {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PENDING" => Ok(Self::Pending),
            "SENT" => Ok(Self::Sent),
            "FAILED" => Ok(Self::Failed),
            other => Err(AppError::internal(format!(
                "invalid offline publication status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OfflineStudentState {
    Scored,
    Absent,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OfflineImportSkipReason {
    Empty,
    Absent,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OfflineResult {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub raw_score: Option<f64>,
    pub note: String,
    pub entered_by_id: Uuid,
    pub entered_at: Timestamp,
    pub updated_at: Timestamp,
    pub publication_status: Option<OfflinePublicationStatus>,
    pub publication_attempts: i32,
    pub publication_error: Option<String>,
    pub last_attempt_at: Option<Timestamp>,
    pub sent_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OfflineRosterRow {
    pub student_id: Uuid,
    pub participant_number: Option<String>,
    pub name: Option<String>,
    pub state: OfflineStudentState,
    pub raw_score: Option<f64>,
    pub note: Option<String>,
    pub publication: Option<OfflinePublicationStatus>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OfflineScheduleRow {
    pub schedule_id: Uuid,
    pub activity_id: Uuid,
    pub semester_id: Uuid,
    pub exam_type: ExamType,
    pub subject_name: Option<String>,
    pub classroom_name: Option<String>,
    pub offline_kind: ExamOfflineKind,
    pub max_score: f64,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub registered: usize,
    pub scored: usize,
    pub absent: usize,
    pub missing: usize,
    pub published: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineImportRejection {
    pub row: usize,
    pub participant_number: Option<String>,
    pub refusal: Refusal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineImportSkip {
    pub row: usize,
    pub participant_number: Option<String>,
    pub reason: OfflineImportSkipReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineImportResult {
    pub saved: usize,
    pub rejected: Vec<OfflineImportRejection>,
    pub skipped: Vec<OfflineImportSkip>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfflinePublicationCounts {
    pub queued: usize,
    pub missing: usize,
    pub absent: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_score_problem_checks_range_and_two_decimals() {
        assert_eq!(offline_score_problem(0.0, 50.0), None);
        assert_eq!(offline_score_problem(42.5, 50.0), None);
        assert_eq!(offline_score_problem(42.75, 50.0), None);
        assert_eq!(offline_score_problem(50.0, 50.0), None);
        assert_eq!(
            offline_score_problem(-0.01, 50.0),
            Some("Nilai harus antara 0 dan 50".to_owned())
        );
        assert_eq!(
            offline_score_problem(50.01, 50.0),
            Some("Nilai harus antara 0 dan 50".to_owned())
        );
        assert_eq!(
            offline_score_problem(f64::NAN, 50.0),
            Some("Nilai harus antara 0 dan 50".to_owned())
        );
        assert_eq!(
            offline_score_problem(12.345, 50.0),
            Some("Nilai paling banyak dua angka di belakang koma".to_owned())
        );
    }

    #[test]
    fn publication_after_edit_handles_untouched_clear_and_resubmit() {
        assert_eq!(
            publication_after_edit(None, None, Some(40.0)),
            PublicationEdit::Keep
        );
        assert_eq!(
            publication_after_edit(Some(40.0), Some(OfflinePublicationStatus::Sent), Some(40.0)),
            PublicationEdit::Keep
        );
        assert_eq!(
            publication_after_edit(Some(40.0), Some(OfflinePublicationStatus::Sent), Some(45.0)),
            PublicationEdit::Requeue
        );
        assert_eq!(
            publication_after_edit(Some(40.0), Some(OfflinePublicationStatus::Pending), None),
            PublicationEdit::Clear
        );
    }

    #[test]
    fn formula_escaping_round_trips_formula_prefixes_and_preserves_normal_text() {
        for raw in ["=1+1", "+SUM(A1)", "-10", "@cmd", "\tfoo", "\rbar"] {
            let escaped = as_sheet_text(raw);
            assert_eq!(escaped, format!("'{raw}"));
            assert_eq!(from_sheet_text(&escaped), raw);
        }
        assert_eq!(as_sheet_text("Ani"), "Ani");
        assert_eq!(from_sheet_text("Ani"), "Ani");
        assert_eq!(from_sheet_text("'Ani"), "'Ani");
    }

    #[test]
    fn filename_slug_and_roster_ordering_match_legacy() {
        assert_eq!(
            score_sheet_filename("Tafsir", "VII A"),
            "score-sheet-tafsir-vii-a.xlsx"
        );
        assert_eq!(score_sheet_filename("   ", "---"), "score-sheet-ujian.xlsx");
        let mk = |num: Option<&str>, name: &str, id: u128| OfflineRosterRow {
            student_id: Uuid::from_u128(id),
            participant_number: num.map(str::to_owned),
            name: Some(name.to_owned()),
            state: OfflineStudentState::Missing,
            raw_score: None,
            note: None,
            publication: None,
        };
        let mut rows = [
            mk(None, "Zaid", 1),
            mk(Some("7-010"), "Budi", 2),
            mk(Some("7-002"), "Ani", 3),
        ];
        rows.sort_by(compare_roster_rows);
        let nums: Vec<Option<&str>> = rows
            .iter()
            .map(|r| r.participant_number.as_deref())
            .collect();
        assert_eq!(nums, vec![Some("7-002"), Some("7-010"), None]);
    }
}
