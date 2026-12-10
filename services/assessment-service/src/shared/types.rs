use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssessmentType {
    Daily,
    Midterm,
    Final,
    Assignment,
    Practical,
}

impl AssessmentType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "DAILY",
            Self::Midterm => "MIDTERM",
            Self::Final => "FINAL",
            Self::Assignment => "ASSIGNMENT",
            Self::Practical => "PRACTICAL",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "DAILY" => Ok(Self::Daily),
            "MIDTERM" => Ok(Self::Midterm),
            "FINAL" => Ok(Self::Final),
            "ASSIGNMENT" => Ok(Self::Assignment),
            "PRACTICAL" => Ok(Self::Practical),
            other => Err(AppError::internal(format!(
                "invalid assessment type: {other}"
            ))),
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttendanceStatus {
    Present,
    Absent,
    Late,
    Excused,
    Sick,
}

impl AttendanceStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Present => "PRESENT",
            Self::Absent => "ABSENT",
            Self::Late => "LATE",
            Self::Excused => "EXCUSED",
            Self::Sick => "SICK",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PRESENT" => Ok(Self::Present),
            "ABSENT" => Ok(Self::Absent),
            "LATE" => Ok(Self::Late),
            "EXCUSED" => Ok(Self::Excused),
            "SICK" => Ok(Self::Sick),
            other => Err(AppError::internal(format!(
                "invalid attendance status: {other}"
            ))),
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PredicateLetter {
    A,
    B,
    C,
    D,
}

impl PredicateLetter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "A" => Ok(Self::A),
            "B" => Ok(Self::B),
            "C" => Ok(Self::C),
            "D" => Ok(Self::D),
            other => Err(AppError::internal(format!(
                "invalid predicate letter: {other}"
            ))),
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PromotionStatus {
    Promoted,
    Retained,
}

impl PromotionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Promoted => "PROMOTED",
            Self::Retained => "RETAINED",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PROMOTED" => Ok(Self::Promoted),
            "RETAINED" => Ok(Self::Retained),
            other => Err(AppError::internal(format!(
                "invalid promotion status: {other}"
            ))),
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CocurricularLevel {
    Sb,
    B,
    C,
    K,
}

impl CocurricularLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sb => "SB",
            Self::B => "B",
            Self::C => "C",
            Self::K => "K",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "SB" => Ok(Self::Sb),
            "B" => Ok(Self::B),
            "C" => Ok(Self::C),
            "K" => Ok(Self::K),
            other => Err(AppError::internal(format!(
                "invalid cocurricular level: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ScaleBand {
    pub min_score: f64,
    pub letter: PredicateLetter,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintSchoolHeader {
    pub name: String,
    pub address_lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignerDto {
    pub name: Option<String>,
    pub number_label: String,
    pub number: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignersDto {
    pub principal: SignerDto,
    pub homeroom_supervisor: SignerDto,
}
