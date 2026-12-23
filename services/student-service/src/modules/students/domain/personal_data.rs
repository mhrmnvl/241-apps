use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::{FamilyStatus, StudentStatus};
use crate::modules::student_parents::domain::ParentRelation;

pub const MAX_IDS_BATCH: usize = 500;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentIdsInput {
    pub ids: Vec<Uuid>,
}

impl StudentIdsInput {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        if self.ids.len() > MAX_IDS_BATCH {
            return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_IDS_BATCH));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentIssueRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentRefDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentDirectoryItemDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub active_classroom_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentByUserDto {
    pub student_id: Option<Uuid>,
    pub status: Option<StudentStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentInternalSearchItemDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub status: StudentStatus,
    pub grade_id: Option<Uuid>,
    pub grade_name: Option<String>,
    pub full_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentPublicSummaryDto {
    pub active_student_count: i64,
    pub graduated_student_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataPartyDto {
    pub name: String,
    pub occupation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentContactDto {
    pub relation: ParentRelation,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub child_order: Option<i32>,
    pub family_status: Option<String>,
    pub previous_school_name: Option<String>,
    pub admitted_at: Option<Date>,
    pub admitted_grade_name: Option<String>,
    pub father: Option<StudentPersonalDataPartyDto>,
    pub mother: Option<StudentPersonalDataPartyDto>,
    pub guardian: Option<StudentPersonalDataPartyDto>,
    pub parent_contacts: Vec<ParentContactDto>,
}

#[derive(Debug, Clone)]
pub(crate) struct RawPersonalDataParent {
    pub relation: String,
    pub is_primary: bool,
    pub name: String,
    pub phone: Option<String>,
    pub occupation_id: Uuid,
}

pub(crate) fn format_family_status_label(raw: Option<&str>) -> Option<String> {
    raw.map(|value| match FamilyStatus::parse(value) {
        Ok(parsed) => parsed.indonesian_label().to_owned(),
        Err(_) => value.to_owned(),
    })
}

pub(crate) fn resolve_personal_data_parties(
    parents: &[RawPersonalDataParent],
    occupations: &HashMap<Uuid, String>,
) -> (
    Option<StudentPersonalDataPartyDto>,
    Option<StudentPersonalDataPartyDto>,
    Option<StudentPersonalDataPartyDto>,
) {
    let to_party = |found: Option<&RawPersonalDataParent>| {
        found.map(|item| StudentPersonalDataPartyDto {
            name: item.name.clone(),
            occupation: occupations.get(&item.occupation_id).cloned(),
        })
    };
    let father = to_party(parents.iter().find(|p| p.relation == "FATHER"));
    let mother = to_party(parents.iter().find(|p| p.relation == "MOTHER"));
    let guardian = to_party(
        parents
            .iter()
            .find(|p| p.is_primary)
            .or_else(|| parents.iter().find(|p| p.relation == "GUARDIAN")),
    );
    (father, mother, guardian)
}

pub(crate) fn parent_contacts(
    parents: Vec<RawPersonalDataParent>,
) -> Result<Vec<ParentContactDto>, AppError> {
    parents
        .into_iter()
        .filter_map(|parent| {
            let phone = parent.phone.filter(|phone| !phone.trim().is_empty())?;
            Some(
                ParentRelation::parse(&parent.relation).map(|relation| ParentContactDto {
                    relation,
                    name: parent.name,
                    phone,
                }),
            )
        })
        .collect()
}
