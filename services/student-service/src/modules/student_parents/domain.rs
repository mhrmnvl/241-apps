use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::personal::{PersonalDto, may_read_personal};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ParentRelation {
    Father,
    Mother,
    Guardian,
}

impl ParentRelation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Father => "FATHER",
            Self::Mother => "MOTHER",
            Self::Guardian => "GUARDIAN",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "FATHER" => Ok(Self::Father),
            "MOTHER" => Ok(Self::Mother),
            "GUARDIAN" => Ok(Self::Guardian),
            _ => Err(AppError::internal(format!("unknown parent relation {raw}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentParentNamedRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentParentParentDto {
    pub id: Uuid,
    pub name: String,
    pub personal: Option<PersonalDto>,
    pub occupation_id: Uuid,
    pub education_id: Option<Uuid>,
    pub occupation: Option<StudentParentNamedRefDto>,
    pub education: Option<StudentParentNamedRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentParentStudentUserProfileDto {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentParentStudentUserDto {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub profile: Option<StudentParentStudentUserProfileDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentParentStudentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<StudentParentStudentUserDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentParentDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub parent_id: Uuid,
    pub relation: ParentRelation,
    pub is_primary: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<StudentParentParentDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student: Option<StudentParentStudentDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateStudentParentInput {
    pub student_id: Uuid,
    pub parent_id: Uuid,
    pub relation: ParentRelation,
    #[serde(default)]
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStudentParentInput {
    #[serde(default)]
    pub relation: Option<ParentRelation>,
    #[serde(default)]
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListStudentParentsFilter {
    pub student_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub relation: Option<ParentRelation>,
    pub is_primary: Option<bool>,
    pub search: Option<String>,
    pub search_personal: bool,
}

impl StudentParentDto {
    pub(crate) fn for_reader(mut self, user: &AuthenticatedUser) -> Self {
        if let Some(parent) = &mut self.parent
            && !may_read_personal(user)
        {
            parent.personal = None;
        }
        self
    }
}
