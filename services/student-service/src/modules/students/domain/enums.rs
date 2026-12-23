use std::fmt;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StudentStatus {
    Active,
    Transferred,
    Dropped,
    Graduated,
}

impl StudentStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Transferred => "TRANSFERRED",
            Self::Dropped => "DROPPED",
            Self::Graduated => "GRADUATED",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ACTIVE" => Ok(Self::Active),
            "TRANSFERRED" => Ok(Self::Transferred),
            "DROPPED" => Ok(Self::Dropped),
            "GRADUATED" => Ok(Self::Graduated),
            _ => Err(AppError::internal(format!("unknown student status {raw}"))),
        }
    }

    pub fn parse_query(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ACTIVE" => Ok(Self::Active),
            "TRANSFERRED" => Ok(Self::Transferred),
            "DROPPED" => Ok(Self::Dropped),
            "GRADUATED" => Ok(Self::Graduated),
            _ => Err(AppError::bad_request("FIELD_INVALID")
                .with("field", "status")
                .with("value", raw)),
        }
    }
}

impl fmt::Display for StudentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FamilyStatus {
    Biological,
    Step,
    Adopted,
}

impl FamilyStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Biological => "BIOLOGICAL",
            Self::Step => "STEP",
            Self::Adopted => "ADOPTED",
        }
    }

    pub const fn indonesian_label(self) -> &'static str {
        match self {
            Self::Biological => "Anak Kandung",
            Self::Step => "Anak Tiri",
            Self::Adopted => "Anak Angkat",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "BIOLOGICAL" => Ok(Self::Biological),
            "STEP" => Ok(Self::Step),
            "ADOPTED" => Ok(Self::Adopted),
            _ => Err(AppError::internal(format!("unknown family status {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserGender {
    Male,
    Female,
}

impl UserGender {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Male => "MALE",
            Self::Female => "FEMALE",
        }
    }
}
