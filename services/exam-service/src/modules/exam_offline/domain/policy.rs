use platform_core::error::Refusal;
use unicode_normalization::UnicodeNormalization;

use crate::modules::exam_activities::ExamOfflineKind;

use super::{OfflinePublicationStatus, OfflineStudentStatus};

pub const SCORE_SHEET_NAME: &str = "Score Sheet";
pub const SCORE_SHEET_HEADERS: [&str; 4] = ["No. Peserta", "Nama", "Score", "Note"];
pub const SCORE_SHEET_ABSENT: &str = "TIDAK HADIR";
pub const SCORE_SHEET_MIME: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub const OFFLINE_IMPORT_MAX_BYTES: usize = 1024 * 1024;
pub const OFFLINE_IMPORT_MAX_ROWS: usize = 500;
pub const OFFLINE_NOTE_MAX: usize = 300;
pub const OFFLINE_PUBLISH_BATCH: i64 = 50;
pub const OFFLINE_PUBLISH_MAX_ROUNDS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicationEdit {
    Keep,
    Clear,
    Requeue,
}

pub const fn offline_kind_label(kind: ExamOfflineKind) -> &'static str {
    match kind {
        ExamOfflineKind::Written => "Written",
        ExamOfflineKind::Practical => "Practical",
    }
}

pub fn offline_score_problem(value: f64, max_score: f64) -> Option<Refusal> {
    if !value.is_finite() || value < 0.0 || value > max_score {
        return Some(
            Refusal::new("FIELD_OUT_OF_RANGE")
                .with("field", "score")
                .with("min", 0)
                .with("max", max_score),
        );
    }
    if (value * 100.0 - (value * 100.0).round()).abs() > 1e-9 {
        return Some(Refusal::new("SCORE_TOO_PRECISE"));
    }
    None
}

pub const fn offline_status_of(absent: bool, raw_score: Option<f64>) -> OfflineStudentStatus {
    if absent {
        OfflineStudentStatus::Absent
    } else if raw_score.is_some() {
        OfflineStudentStatus::Scored
    } else {
        OfflineStudentStatus::Missing
    }
}

pub fn publication_after_edit(
    existing_score: Option<f64>,
    existing_status: Option<OfflinePublicationStatus>,
    new_score: Option<f64>,
) -> PublicationEdit {
    if existing_status.is_none() {
        return PublicationEdit::Keep;
    }
    if new_score.is_none() {
        return PublicationEdit::Clear;
    }
    if existing_score == new_score {
        return PublicationEdit::Keep;
    }
    PublicationEdit::Requeue
}

fn is_formula_start(value: &str) -> bool {
    matches!(
        value.as_bytes().first().copied(),
        Some(b'=' | b'+' | b'-' | b'@' | b'\t' | b'\r')
    )
}

pub fn as_sheet_text(value: &str) -> String {
    if is_formula_start(value) {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

pub fn from_sheet_text(value: &str) -> String {
    if let Some(rest) = value.strip_prefix('\'')
        && is_formula_start(rest)
    {
        return rest.to_owned();
    }
    value.to_owned()
}

fn slug(value: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in value.nfkd().flat_map(char::to_lowercase) {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            out.push(ch);
            dash = false;
        } else {
            dash = true;
        }
    }
    out
}

pub fn score_sheet_filename(subject_name: &str, classroom_name: &str) -> String {
    let parts: Vec<String> = [slug(subject_name), slug(classroom_name)]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect();
    let suffix = if parts.is_empty() {
        "ujian".to_owned()
    } else {
        parts.join("-")
    };
    format!("score-sheet-{suffix}.xlsx")
}
