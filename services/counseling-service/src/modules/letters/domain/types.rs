use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LetterType {
    ParentSummons,
    WarningLetter,
    StatementLetter,
    Dispensation,
    AttendanceNotice,
}

impl LetterType {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::ParentSummons => "PARENT_SUMMONS",
            Self::WarningLetter => "WARNING_LETTER",
            Self::StatementLetter => "STATEMENT_LETTER",
            Self::Dispensation => "DISPENSATION",
            Self::AttendanceNotice => "ATTENDANCE_NOTICE",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PARENT_SUMMONS" => Ok(Self::ParentSummons),
            "WARNING_LETTER" => Ok(Self::WarningLetter),
            "STATEMENT_LETTER" => Ok(Self::StatementLetter),
            "DISPENSATION" => Ok(Self::Dispensation),
            "ATTENDANCE_NOTICE" => Ok(Self::AttendanceNotice),
            _ => Err(AppError::internal(format!("invalid letter_type: {raw}"))),
        }
    }

    pub(crate) fn default_code(self) -> &'static str {
        match self {
            Self::ParentSummons => "PO",
            Self::WarningLetter => "SP",
            Self::StatementLetter => "PS",
            Self::Dispensation => "SDIS",
            Self::AttendanceNotice => "SPEM",
        }
    }

    pub(crate) fn counter_scope(self) -> &'static str {
        match self {
            Self::ParentSummons => "LETTER:PARENT_SUMMONS",
            Self::WarningLetter => "LETTER:WARNING_LETTER",
            Self::StatementLetter => "LETTER:STATEMENT_LETTER",
            Self::Dispensation => "LETTER:DISPENSATION",
            Self::AttendanceNotice => "LETTER:ATTENDANCE_NOTICE",
        }
    }

    pub(crate) fn all() -> [Self; 5] {
        [
            Self::ParentSummons,
            Self::WarningLetter,
            Self::StatementLetter,
            Self::Dispensation,
            Self::AttendanceNotice,
        ]
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LetterStatus {
    #[default]
    Draft,
    Issued,
    SignedArchived,
    Voided,
}

impl LetterStatus {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Issued => "ISSUED",
            Self::SignedArchived => "SIGNED_ARCHIVED",
            Self::Voided => "VOIDED",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "DRAFT" => Ok(Self::Draft),
            "ISSUED" => Ok(Self::Issued),
            "SIGNED_ARCHIVED" => Ok(Self::SignedArchived),
            "VOIDED" => Ok(Self::Voided),
            _ => Err(AppError::internal(format!("invalid letter_status: {raw}"))),
        }
    }

    pub(crate) fn can_edit_draft(self) -> bool {
        matches!(self, Self::Draft)
    }

    pub(crate) fn can_archive_or_void(self) -> bool {
        matches!(self, Self::Issued | Self::SignedArchived)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LetterSubjectKind {
    Student,
    ExternalPerson,
}

impl LetterSubjectKind {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Student => "STUDENT",
            Self::ExternalPerson => "EXTERNAL_PERSON",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "STUDENT" => Ok(Self::Student),
            "EXTERNAL_PERSON" => Ok(Self::ExternalPerson),
            _ => Err(AppError::internal(format!("invalid subject_kind: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "text", rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SignerRoleSlot {
    Principal,
    StudentAffairs,
    Counselor,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LetterAssetKind {
    #[serde(alias = "logo")]
    Logo,
    #[serde(alias = "stamp")]
    Stamp,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum LetterSortBy {
    #[default]
    #[serde(alias = "letterDate")]
    LetterDate,
    #[serde(alias = "letterNumber")]
    LetterNumber,
    #[serde(alias = "status")]
    Status,
    #[serde(alias = "createdAt")]
    CreatedAt,
}

impl LetterSortBy {
    pub(crate) fn as_sql_column(self) -> &'static str {
        match self {
            Self::LetterDate => "cl.letter_date",
            Self::LetterNumber => "cl.letter_number",
            Self::Status => "cl.status",
            Self::CreatedAt => "cl.created_at",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn letter_sort_by_accepts_screaming_and_camel_case() -> TestResult {
        let screaming: LetterSortBy = serde_json::from_str("\"LETTER_NUMBER\"")?;
        let camel: LetterSortBy = serde_json::from_str("\"letterNumber\"")?;
        assert_eq!(screaming, LetterSortBy::LetterNumber);
        assert_eq!(camel, LetterSortBy::LetterNumber);
        assert_eq!(
            serde_json::to_string(&LetterSortBy::LetterDate)?,
            "\"LETTER_DATE\""
        );
        Ok(())
    }
}
