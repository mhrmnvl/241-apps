use std::collections::HashMap;
use std::sync::OnceLock;

use platform_core::error::Refusal;
use regex::Regex;

use crate::modules::exam_offline::domain::{
    OFFLINE_NOTE_MAX, OfflineImportSkipReason, OfflineRosterRow, OfflineStudentStatus,
    SCORE_SHEET_ABSENT, from_sheet_text, offline_score_problem,
};
use crate::modules::exam_offline::sheet_parser::ScoreSheetRow;

static NUMBER_RE: OnceLock<Option<Regex>> = OnceLock::new();

pub(super) enum RowCheck<'a> {
    Reject(Refusal),
    Skip(OfflineImportSkipReason),
    Accept {
        student: &'a OfflineRosterRow,
        raw_score: f64,
        note: Option<String>,
    },
}

fn reject<'a>(code: &str) -> RowCheck<'a> {
    RowCheck::Reject(Refusal::new(code))
}

pub(super) fn number_key(value: &str) -> String {
    value.trim().to_uppercase()
}

fn is_valid_number_str(raw: &str) -> bool {
    NUMBER_RE
        .get_or_init(|| Regex::new(r"^-?\d+(?:[.,]\d+)?$").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(raw))
}

pub(super) fn check_row<'a>(
    line: &ScoreSheetRow,
    by_number: &HashMap<String, &'a OfflineRosterRow>,
    seen: &HashMap<String, usize>,
    max_score: f64,
) -> RowCheck<'a> {
    let key = number_key(&line.participant_number);
    if key.is_empty() {
        return reject("PARTICIPANT_NUMBER_EMPTY");
    }
    if seen.get(&key).copied().unwrap_or(0) > 1 {
        return reject("DUPLICATE_PARTICIPANT_NUMBER");
    }
    let Some(&student) = by_number.get(&key) else {
        return reject("PARTICIPANT_NOT_IN_CLASSROOM");
    };
    if line.score.is_empty() {
        return RowCheck::Skip(OfflineImportSkipReason::Empty);
    }
    if student.status == OfflineStudentStatus::Absent {
        if line.score.eq_ignore_ascii_case(SCORE_SHEET_ABSENT) {
            return RowCheck::Skip(OfflineImportSkipReason::Absent);
        }
        return reject("STUDENT_ABSENT");
    }
    if !is_valid_number_str(&line.score) {
        return reject("SCORE_NOT_A_NUMBER");
    }
    let Ok(raw_score) = line.score.replace(',', ".").parse::<f64>() else {
        return reject("SCORE_NOT_A_NUMBER");
    };
    if let Some(problem) = offline_score_problem(raw_score, max_score) {
        return RowCheck::Reject(problem);
    }
    let note = line.note.as_deref().map(|n| from_sheet_text(n.trim()));
    if let Some(ref text) = note
        && text.chars().count() > OFFLINE_NOTE_MAX
    {
        return RowCheck::Reject(
            Refusal::new("FIELD_TOO_LONG")
                .with("field", "notes")
                .with("max", OFFLINE_NOTE_MAX),
        );
    }
    RowCheck::Accept {
        student,
        raw_score,
        note,
    }
}
