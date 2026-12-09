use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum IncidentKind {
    Violation,
    Tardiness,
}

impl IncidentKind {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Violation => "VIOLATION",
            Self::Tardiness => "TARDINESS",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "VIOLATION" => Ok(Self::Violation),
            "TARDINESS" => Ok(Self::Tardiness),
            _ => Err(AppError::internal(format!("invalid incident kind: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum IncidentStatus {
    #[default]
    Open,
    FollowUp,
    Resolved,
}

impl IncidentStatus {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::FollowUp => "FOLLOW_UP",
            Self::Resolved => "RESOLVED",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "OPEN" => Ok(Self::Open),
            "FOLLOW_UP" => Ok(Self::FollowUp),
            "RESOLVED" => Ok(Self::Resolved),
            _ => Err(AppError::internal(format!("invalid status: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum IncidentSortBy {
    #[default]
    #[serde(alias = "occurredOn")]
    OccurredOn,
    #[serde(alias = "severity")]
    Severity,
    #[serde(alias = "status")]
    Status,
    #[serde(alias = "createdAt")]
    CreatedAt,
}

impl IncidentSortBy {
    pub(crate) fn as_sql_column(self) -> &'static str {
        match self {
            Self::OccurredOn => "si.occurred_on",
            Self::Severity => "si.severity",
            Self::Status => "si.status",
            Self::CreatedAt => "si.created_at",
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateIncidentInput {
    pub kind: IncidentKind,
    pub student_id: Uuid,
    pub ethics_rule_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub occurred_on: NaiveDate,
    pub occurred_time: Option<String>,
    pub severity: Option<EthicsSeverity>,
    pub points: Option<i32>,
    pub summary: String,
    pub chronology: Option<String>,
    pub location: Option<String>,
    pub action_taken: Option<String>,
    pub reported_by_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateIncidentInput {
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub ethics_rule_id: PatchField<Uuid>,
    pub occurred_on: Option<NaiveDate>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub occurred_time: PatchField<String>,
    pub severity: Option<EthicsSeverity>,
    pub points: Option<i32>,
    pub summary: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub chronology: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub location: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub action_taken: PatchField<String>,
    pub status: Option<IncidentStatus>,
}

pub(crate) fn check_len(value: &str, label: &str, max_chars: usize) -> Result<(), AppError> {
    if value.chars().count() > max_chars {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_chars} karakter"
        )));
    }
    Ok(())
}

fn require_text(raw: &str, label: &str, max_chars: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    check_len(trimmed, label, max_chars)?;
    Ok(trimmed.to_owned())
}

pub(crate) fn trim_opt(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn validate_points(points: i32) -> Result<i32, AppError> {
    (points >= 0)
        .then_some(points)
        .ok_or_else(|| AppError::bad_request("Poin pelanggaran tidak boleh negatif"))
}

pub(crate) fn validate_hh_mm(raw: &str) -> Result<String, AppError> {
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

impl CreateIncidentInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.summary = require_text(&self.summary, "Ringkasan insiden", 300)?;
        self.points = self.points.map(validate_points).transpose()?;
        self.occurred_time = trim_opt(self.occurred_time)
            .map(|v| validate_hh_mm(&v))
            .transpose()?;
        if self.kind == IncidentKind::Tardiness && self.occurred_time.is_none() {
            return Err(AppError::bad_request(
                "Jam datang (HH:mm) wajib diisi untuk kesiangan",
            ));
        }
        self.chronology = trim_opt(self.chronology);
        self.location = trim_opt(self.location);
        if let Some(ref loc) = self.location {
            check_len(loc, "Lokasi", 150)?;
        }
        self.action_taken = trim_opt(self.action_taken);
        Ok(self)
    }
}

impl UpdateIncidentInput {
    pub(crate) fn validate(mut self, kind: IncidentKind) -> Result<Self, AppError> {
        if let Some(raw) = self.summary {
            self.summary = Some(require_text(&raw, "Ringkasan insiden", 300)?);
        }
        self.points = self.points.map(validate_points).transpose()?;
        self.occurred_time = self.occurred_time.normalize();
        if kind == IncidentKind::Tardiness && matches!(self.occurred_time, PatchField::Clear) {
            return Err(AppError::bad_request(
                "Jam datang (HH:mm) wajib diisi untuk kesiangan",
            ));
        }
        if let PatchField::Set(time) = self.occurred_time {
            self.occurred_time = PatchField::Set(validate_hh_mm(&time)?);
        }
        self.chronology = self.chronology.normalize();
        self.location = self.location.normalize();
        if let PatchField::Set(ref loc) = self.location {
            check_len(loc, "Lokasi", 150)?;
        }
        self.action_taken = self.action_taken.normalize();
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::NaiveDate;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn valid_tardiness() -> CreateIncidentInput {
        CreateIncidentInput {
            kind: IncidentKind::Tardiness,
            student_id: Uuid::new_v4(),
            ethics_rule_id: None,
            semester_id: None,
            occurred_on: NaiveDate::from_ymd_opt(2026, 8, 12).unwrap_or_default(),
            occurred_time: Some(" 07:15 ".to_owned()),
            severity: None,
            points: None,
            summary: " Terlambat apel pagi ".to_owned(),
            chronology: None,
            location: Some(" Gerbang Utama ".to_owned()),
            action_taken: None,
            reported_by_user_id: None,
        }
    }

    fn valid_violation() -> CreateIncidentInput {
        CreateIncidentInput {
            kind: IncidentKind::Violation,
            student_id: Uuid::new_v4(),
            ethics_rule_id: Some(Uuid::new_v4()),
            semester_id: None,
            occurred_on: NaiveDate::from_ymd_opt(2026, 8, 12).unwrap_or_default(),
            occurred_time: None,
            severity: Some(EthicsSeverity::Moderate),
            points: Some(15),
            summary: " Tidak memakai seragam lengkap ".to_owned(),
            chronology: Some("  Diperiksa di lapangan  ".to_owned()),
            location: None,
            action_taken: None,
            reported_by_user_id: None,
        }
    }

    #[test]
    fn tardiness_requires_valid_hh_mm_and_accepts_07_15() -> TestResult {
        for invalid in [
            None,
            Some(""),
            Some("25:00"),
            Some("7:5"),
            Some("12:60"),
            Some("ab:cd"),
        ] {
            let mut input = valid_tardiness();
            input.occurred_time = invalid.map(str::to_owned);
            let status = input.validate().err().map(|e| e.status_code());
            assert_eq!(
                status,
                Some(StatusCode::BAD_REQUEST),
                "expected 400 for {invalid:?}"
            );
        }

        let valid = valid_tardiness().validate()?;
        assert_eq!(valid.occurred_time.as_deref(), Some("07:15"));
        assert_eq!(valid.summary, "Terlambat apel pagi");
        assert_eq!(valid.location.as_deref(), Some("Gerbang Utama"));
        Ok(())
    }

    #[test]
    fn create_rejects_blank_summary_and_negative_points() {
        let mut blank_violation = valid_violation();
        blank_violation.summary = "   ".to_owned();
        assert_eq!(
            blank_violation.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut blank_tardiness = valid_tardiness();
        blank_tardiness.summary = "\t\n".to_owned();
        assert_eq!(
            blank_tardiness.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut neg_points = valid_violation();
        neg_points.points = Some(-1);
        assert_eq!(
            neg_points.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
    }

    #[test]
    fn update_rejects_blank_summary_negative_points_and_tardiness_clear_time() {
        let clear_tardiness = UpdateIncidentInput {
            occurred_time: PatchField::Clear,
            ..UpdateIncidentInput::default()
        };
        assert_eq!(
            clear_tardiness
                .validate(IncidentKind::Tardiness)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let bad_time = UpdateIncidentInput {
            occurred_time: PatchField::Set("24:00".to_owned()),
            ..UpdateIncidentInput::default()
        };
        assert_eq!(
            bad_time
                .validate(IncidentKind::Violation)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let blank_summary = UpdateIncidentInput {
            summary: Some("  ".to_owned()),
            ..UpdateIncidentInput::default()
        };
        assert_eq!(
            blank_summary
                .validate(IncidentKind::Violation)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let neg_points = UpdateIncidentInput {
            points: Some(-10),
            ..UpdateIncidentInput::default()
        };
        assert_eq!(
            neg_points
                .validate(IncidentKind::Violation)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
    }

    #[test]
    fn update_normalizes_optional_patch_fields() -> TestResult {
        let normalized = UpdateIncidentInput {
            chronology: PatchField::Set("   ".to_owned()),
            location: PatchField::Set(" Kelas 8B ".to_owned()),
            ..UpdateIncidentInput::default()
        }
        .validate(IncidentKind::Violation)?;
        assert_eq!(normalized.chronology, PatchField::Clear);
        assert_eq!(normalized.location, PatchField::Set("Kelas 8B".to_owned()));
        Ok(())
    }

    #[test]
    fn sort_by_deserializes_screaming_and_camel_case() -> TestResult {
        let screaming: IncidentSortBy = serde_json::from_str("\"OCCURRED_ON\"")?;
        let camel: IncidentSortBy = serde_json::from_str("\"occurredOn\"")?;
        assert_eq!(screaming, IncidentSortBy::OccurredOn);
        assert_eq!(camel, IncidentSortBy::OccurredOn);
        Ok(())
    }
}
