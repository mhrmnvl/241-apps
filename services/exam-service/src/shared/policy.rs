use std::fmt;
use std::str::FromStr;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamType {
    Daily,
    Assignment,
    Midterm,
    Final,
}

impl ExamType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "DAILY",
            Self::Assignment => "ASSIGNMENT",
            Self::Midterm => "MIDTERM",
            Self::Final => "FINAL",
        }
    }
}

impl fmt::Display for ExamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExamType {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DAILY" => Ok(Self::Daily),
            "ASSIGNMENT" => Ok(Self::Assignment),
            "MIDTERM" => Ok(Self::Midterm),
            "FINAL" => Ok(Self::Final),
            _ => Err(AppError::bad_request("UNKNOWN_EXAM_TYPE")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamCategory {
    Exam,
    NonExam,
}

pub const fn category_of(exam_type: ExamType) -> ExamCategory {
    match exam_type {
        ExamType::Midterm | ExamType::Final => ExamCategory::Exam,
        ExamType::Daily | ExamType::Assignment => ExamCategory::NonExam,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPolicy {
    pub violation_limit: i32,
    pub focus_threshold_ms: i32,
    pub heartbeat_interval_ms: i32,
    pub gap_recorded_ms: i32,
    pub gap_token_ms: i32,
    pub gap_violation_from: i32,
    pub token_slot_seconds: i32,
    pub late_tolerance_minutes: i32,
    pub min_submit_minutes: i32,
    pub auto_open_lead_minutes: i32,
    pub auto_close_grace_minutes: i32,
    pub shuffle_questions: bool,
    pub shuffle_choices: bool,
    pub allow_web: bool,
}

const STANDARD_POLICY: ExamPolicy = ExamPolicy {
    violation_limit: 3,
    focus_threshold_ms: 10_000,
    heartbeat_interval_ms: 15_000,
    gap_recorded_ms: 60_000,
    gap_token_ms: 300_000,
    gap_violation_from: 2,
    token_slot_seconds: 600,
    late_tolerance_minutes: 15,
    min_submit_minutes: 0,
    auto_open_lead_minutes: 5,
    auto_close_grace_minutes: 15,
    shuffle_questions: true,
    shuffle_choices: true,
    allow_web: true,
};

const ASSIGNMENT_POLICY: ExamPolicy = ExamPolicy {
    gap_recorded_ms: 300_000,
    gap_token_ms: 1_800_000,
    gap_violation_from: 3,
    ..STANDARD_POLICY
};

pub const DEFAULT_POLICIES: [(ExamType, ExamPolicy); 4] = [
    (ExamType::Daily, STANDARD_POLICY),
    (ExamType::Assignment, ASSIGNMENT_POLICY),
    (ExamType::Midterm, STANDARD_POLICY),
    (ExamType::Final, STANDARD_POLICY),
];

pub const fn default_policy(exam_type: ExamType) -> ExamPolicy {
    match exam_type {
        ExamType::Assignment => ASSIGNMENT_POLICY,
        ExamType::Daily | ExamType::Midterm | ExamType::Final => STANDARD_POLICY,
    }
}

fn read_int(
    src: &Map<String, Value>,
    k: &str,
    min: i32,
    max: i32,
    fb: i32,
) -> Result<i32, AppError> {
    let Some(raw) = src.get(k).filter(|v| !v.is_null()) else {
        return Ok(fb);
    };
    let Some(num) = raw.as_i64() else {
        return Err(AppError::bad_request("FIELD_INVALID").with("field", k));
    };
    i32::try_from(num)
        .ok()
        .filter(|&v| v >= min && v <= max)
        .ok_or_else(|| {
            AppError::bad_request("FIELD_OUT_OF_RANGE")
                .with("field", k)
                .with("min", min)
                .with("max", max)
        })
}

fn read_bool(src: &Map<String, Value>, k: &str, fb: bool) -> Result<bool, AppError> {
    let Some(raw) = src.get(k).filter(|v| !v.is_null()) else {
        return Ok(fb);
    };
    raw.as_bool()
        .ok_or_else(|| AppError::bad_request("FIELD_INVALID").with("field", k))
}

pub fn parse_policy(value: &Value, b: ExamPolicy) -> Result<ExamPolicy, AppError> {
    let empty = Map::new();
    let s = value.as_object().unwrap_or(&empty);
    let p = ExamPolicy {
        violation_limit: read_int(s, "violationLimit", 1, 10, b.violation_limit)?,
        focus_threshold_ms: read_int(s, "focusThresholdMs", 3_000, 60_000, b.focus_threshold_ms)?,
        heartbeat_interval_ms: read_int(
            s,
            "heartbeatIntervalMs",
            10_000,
            120_000,
            b.heartbeat_interval_ms,
        )?,
        gap_recorded_ms: read_int(s, "gapRecordedMs", 30_000, 600_000, b.gap_recorded_ms)?,
        gap_token_ms: read_int(s, "gapTokenMs", 30_000, 3_600_000, b.gap_token_ms)?,
        gap_violation_from: read_int(s, "gapViolationFrom", 1, 5, b.gap_violation_from)?,
        token_slot_seconds: read_int(s, "tokenSlotSeconds", 300, 3_600, b.token_slot_seconds)?,
        late_tolerance_minutes: read_int(
            s,
            "lateToleranceMinutes",
            0,
            120,
            b.late_tolerance_minutes,
        )?,
        min_submit_minutes: read_int(s, "minSubmitMinutes", 0, 180, b.min_submit_minutes)?,
        auto_open_lead_minutes: read_int(
            s,
            "autoOpenLeadMinutes",
            0,
            60,
            b.auto_open_lead_minutes,
        )?,
        auto_close_grace_minutes: read_int(
            s,
            "autoCloseGraceMinutes",
            0,
            240,
            b.auto_close_grace_minutes,
        )?,
        shuffle_questions: read_bool(s, "shuffleQuestions", b.shuffle_questions)?,
        shuffle_choices: read_bool(s, "shuffleChoices", b.shuffle_choices)?,
        allow_web: read_bool(s, "allowWeb", b.allow_web)?,
    };
    if p.gap_token_ms < p.gap_recorded_ms {
        return Err(AppError::bad_request("ABSENCE_GAPS_OUT_OF_ORDER"));
    }
    Ok(p)
}

pub fn try_parse_policy(value: &Value, base: ExamPolicy) -> Option<ExamPolicy> {
    parse_policy(value, base).ok()
}

#[cfg(test)]
mod tests {
    use platform_core::error::Refusal;
    use serde_json::json;

    use super::*;

    #[test]
    fn parses_full_and_partial_policy_with_defaults() -> Result<(), AppError> {
        let base = default_policy(ExamType::Midterm);
        assert_eq!(parse_policy(&json!({}), base)?, base);
        assert_eq!(parse_policy(&json!(null), base)?, base);

        let partial = parse_policy(
            &json!({"violationLimit": 5, "allowWeb": false, "autoOpenLeadMinutes": 10}),
            base,
        )?;
        assert_eq!(partial.violation_limit, 5);
        assert!(!partial.allow_web);
        assert_eq!(partial.auto_open_lead_minutes, 10);
        assert_eq!(partial.auto_close_grace_minutes, 15);
        Ok(())
    }

    #[test]
    fn enforces_numeric_bounds_integer_check_booleans_and_gap_order() {
        let base = default_policy(ExamType::Midterm);

        let out_of_range = |field: &str, min: i32, max: i32| {
            Refusal::new("FIELD_OUT_OF_RANGE")
                .with("field", field)
                .with("min", min)
                .with("max", max)
        };
        let invalid = |field: &str| Refusal::new("FIELD_INVALID").with("field", field);
        for (input, expected) in [
            (
                json!({"violationLimit": 0}),
                out_of_range("violationLimit", 1, 10),
            ),
            (
                json!({"lateToleranceMinutes": 121}),
                out_of_range("lateToleranceMinutes", 0, 120),
            ),
            (
                json!({"focusThresholdMs": 1500.5}),
                invalid("focusThresholdMs"),
            ),
            (json!({"shuffleChoices": "no"}), invalid("shuffleChoices")),
        ] {
            let refused = parse_policy(&input, base).err().map(AppError::into_refusal);
            assert_eq!(refused, Some(expected));
        }

        let err_gap = parse_policy(
            &json!({"gapRecordedMs": 600_000, "gapTokenMs": 300_000}),
            base,
        )
        .err();
        assert_eq!(
            err_gap.map(|e| e.into_refusal().code).as_deref(),
            Some("ABSENCE_GAPS_OUT_OF_ORDER")
        );

        assert!(try_parse_policy(&json!({"violationLimit": 0}), base).is_none());
        assert_eq!(
            try_parse_policy(&json!({"violationLimit": 4}), base).map(|p| p.violation_limit),
            Some(4)
        );
    }
}
