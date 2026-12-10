use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const SCHOOL_CODE: &str = "241";
pub const GRADE_LEVEL_WIDTH: usize = 2;
pub const ORDINAL_WIDTH: usize = 3;
pub const MAX_LOOKUP_STUDENT_IDS: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantNumberDto {
    pub number: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantNumberEntryDto {
    pub student_id: Uuid,
    pub number: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueParticipantNumbersInput {
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueParticipantNumbersResult {
    pub issued: usize,
    pub skipped: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LookupParticipantNumbersInput {
    pub semester_id: Uuid,
    pub student_ids: Vec<Uuid>,
}

impl LookupParticipantNumbersInput {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        if self.student_ids.len() > MAX_LOOKUP_STUDENT_IDS {
            return Err(AppError::bad_request(format!(
                "Maksimal {MAX_LOOKUP_STUDENT_IDS} ID siswa per permintaan"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingParticipantNumber {
    pub student_id: Uuid,
    pub grade_level: i32,
    pub ordinal: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuanceCandidate {
    pub student_id: Uuid,
    pub nis: String,
    pub name: Option<String>,
    pub grade_level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewParticipantNumber {
    pub student_id: Uuid,
    pub grade_level: i32,
    pub ordinal: i32,
    pub number: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParticipantNumberDomainError {
    InvalidAcademicYearName,
    InvalidSequence(i32),
}

impl ParticipantNumberDomainError {
    pub fn message(&self, semester_id: Uuid) -> String {
        match self {
            Self::InvalidAcademicYearName => format!(
                "Semester {semester_id} tidak memiliki nama tahun ajaran yang diawali 4 digit tahun"
            ),
            Self::InvalidSequence(sequence) => format!(
                "Semester {semester_id} memiliki urutan {sequence}; nomor peserta memerlukan urutan 1-9"
            ),
        }
    }
}

impl fmt::Display for ParticipantNumberDomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAcademicYearName => {
                f.write_str("Nama tahun ajaran harus diawali 4 digit tahun")
            }
            Self::InvalidSequence(sequence) => {
                write!(
                    f,
                    "Urutan semester {sequence} harus berada pada rentang 1-9"
                )
            }
        }
    }
}

impl std::error::Error for ParticipantNumberDomainError {}

pub fn build_prefix(
    academic_year_name: Option<&str>,
    sequence: i32,
) -> Result<String, ParticipantNumberDomainError> {
    let year_head = academic_year_name
        .and_then(|name| name.get(..4))
        .filter(|head| head.bytes().all(|byte| byte.is_ascii_digit()))
        .ok_or(ParticipantNumberDomainError::InvalidAcademicYearName)?;
    if !(1..=9).contains(&sequence) {
        return Err(ParticipantNumberDomainError::InvalidSequence(sequence));
    }
    let start_year = year_head
        .parse::<u32>()
        .map_err(|_| ParticipantNumberDomainError::InvalidAcademicYearName)?;
    let short_year = start_year % 100;
    Ok(format!("{SCHOOL_CODE}-{short_year:02}{sequence}-"))
}

pub fn plan_issuance(
    prefix: &str,
    existing: &[ExistingParticipantNumber],
    candidates: &[IssuanceCandidate],
) -> Vec<NewParticipantNumber> {
    let mut numbered: HashSet<Uuid> = existing.iter().map(|row| row.student_id).collect();
    let mut max_ordinal: HashMap<i32, i32> = HashMap::new();
    for row in existing {
        max_ordinal
            .entry(row.grade_level)
            .and_modify(|current| *current = (*current).max(row.ordinal))
            .or_insert(row.ordinal);
    }

    let mut ordered: Vec<&IssuanceCandidate> = candidates.iter().collect();
    ordered.sort_by(|left, right| compare_candidates(left, right));

    let mut drafts = Vec::new();
    for candidate in ordered {
        if !numbered.insert(candidate.student_id) {
            continue;
        }
        let next = max_ordinal.entry(candidate.grade_level).or_insert(0);
        *next += 1;
        let ordinal = *next;
        drafts.push(NewParticipantNumber {
            student_id: candidate.student_id,
            grade_level: candidate.grade_level,
            ordinal,
            number: format_participant_number(prefix, candidate.grade_level, ordinal),
        });
    }
    drafts
}

fn format_participant_number(prefix: &str, grade_level: i32, ordinal: i32) -> String {
    let grade_w = GRADE_LEVEL_WIDTH;
    let ord_w = ORDINAL_WIDTH;
    format!("{prefix}{grade_level:0grade_w$}-{ordinal:0ord_w$}")
}

fn normalized_name(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|value| !value.is_empty())
}

fn compare_optional_name(left: Option<&str>, right: Option<&str>) -> Ordering {
    match (normalized_name(left), normalized_name(right)) {
        (Some(a), Some(b)) => a
            .to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn compare_candidates(left: &IssuanceCandidate, right: &IssuanceCandidate) -> Ordering {
    left.grade_level
        .cmp(&right.grade_level)
        .then_with(|| compare_optional_name(left.name.as_deref(), right.name.as_deref()))
        .then_with(|| left.nis.cmp(&right.nis))
        .then_with(|| left.student_id.cmp(&right.student_id))
}
