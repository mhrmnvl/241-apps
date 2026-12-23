use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::personal::{PersonalDto, may_read_personal};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
pub enum IncomeRange {
    #[serde(rename = "BELOW_500K")]
    Below500K,
    #[serde(rename = "BETWEEN_500K_1M")]
    Between500K1M,
    #[serde(rename = "BETWEEN_1M_2M")]
    Between1M2M,
    #[serde(rename = "BETWEEN_2M_3M")]
    Between2M3M,
    #[serde(rename = "ABOVE_3M")]
    Above3M,
}

impl IncomeRange {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Below500K => "BELOW_500K",
            Self::Between500K1M => "BETWEEN_500K_1M",
            Self::Between1M2M => "BETWEEN_1M_2M",
            Self::Between2M3M => "BETWEEN_2M_3M",
            Self::Above3M => "ABOVE_3M",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "BELOW_500K" => Ok(Self::Below500K),
            "BETWEEN_500K_1M" => Ok(Self::Between500K1M),
            "BETWEEN_1M_2M" => Ok(Self::Between1M2M),
            "BETWEEN_2M_3M" => Ok(Self::Between2M3M),
            "ABOVE_3M" => Ok(Self::Above3M),
            _ => Err(AppError::internal(format!("unknown income range {raw}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentNamedRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentStudentLinkDto {
    pub student_id: Uuid,
    pub is_primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentCountDto {
    pub student_parents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentOccupationCountDto {
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentDto {
    pub id: Uuid,
    pub name: String,
    pub personal: Option<PersonalDto>,
    pub occupation_id: Uuid,
    pub education_id: Option<Uuid>,
    pub income: Option<IncomeRange>,
    pub occupation: Option<ParentNamedRefDto>,
    pub education: Option<ParentNamedRefDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub students: Option<Vec<ParentStudentLinkDto>>,
    #[serde(rename = "_count", skip_serializing_if = "Option::is_none")]
    pub count: Option<ParentCountDto>,
}

impl ParentDto {
    pub(crate) fn for_reader(mut self, user: &AuthenticatedUser) -> Self {
        self.personal = self.personal.filter(|_| may_read_personal(user));
        self
    }
}
