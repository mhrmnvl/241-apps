use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::AppError;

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

impl fmt::Display for UserGender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for UserGender {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "MALE" => Ok(Self::Male),
            "FEMALE" => Ok(Self::Female),
            _ => Err(AppError::bad_request("FIELD_INVALID").with("field", "gender")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UserGender;

    #[test]
    fn reads_the_text_it_writes_and_refuses_the_rest() {
        for gender in [UserGender::Male, UserGender::Female] {
            assert_eq!(gender.as_str().parse::<UserGender>().ok(), Some(gender));
        }
        assert!("male".parse::<UserGender>().is_err());
        assert!("".parse::<UserGender>().is_err());
    }
}
