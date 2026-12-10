use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::employee_positions::domain::EmployeePositionDto;
use crate::modules::employment_types::domain::EmploymentTypeDto;
use crate::platform::account_provisioning::{AccountProfile, AccountRecord};
use crate::platform::profile_lookup::ProfileSummary;

pub type ProfileResponseDto = AccountProfile;
pub type EmployeeAccountStatusDto = AccountRecord;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeProfileRefDto {
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    pub birth_date: NaiveDate,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeUserDto {
    pub id: Uuid,
    pub identifier: String,
    pub is_active: bool,
    pub profile: Option<EmployeeProfileRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_id: Uuid,
    pub employment_type: EmploymentTypeDto,
    pub user: Option<EmployeeUserDto>,
    pub positions: Vec<EmployeePositionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NamedTotalDto {
    pub name: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeSummaryDto {
    pub active_total: i64,
    pub by_employment_type: Vec<NamedTotalDto>,
    pub by_position_category: Vec<NamedTotalDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeePublicLeadershipDto {
    pub user_id: Uuid,
    pub position_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeePublicSummaryDto {
    pub total_employees: i64,
    pub teacher_count: i64,
    pub staff_count: i64,
    pub leadership: Vec<EmployeePublicLeadershipDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDirectoryDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub positions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeRefDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeNumbersDto {
    pub nip: Option<String>,
    pub nuptk: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeIdByUserDto {
    pub employee_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeExistsDto {
    pub exists: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct EmployeeRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_id: Uuid,
    pub employment_type: EmploymentTypeDto,
    pub positions: Vec<EmployeePositionDto>,
}

#[derive(Debug, Clone)]
pub(crate) struct PublicSummaryPositionRow {
    pub employee_id: Uuid,
    pub user_id: Uuid,
    pub position_name: String,
    pub category_code: String,
}

pub(crate) fn user_from_profile(profile: ProfileSummary) -> EmployeeUserDto {
    EmployeeUserDto {
        id: profile.user_id,
        identifier: profile.identifier,
        is_active: profile.is_active,
        profile: Some(EmployeeProfileRefDto {
            name: profile.name,
            nik: profile.nik,
            gender: profile.gender,
            birth_place: profile.birth_place,
            birth_date: profile.birth_date,
            email: profile.email,
            phone: profile.phone,
        }),
    }
}

pub(crate) fn attach_user(record: EmployeeRecord, user: Option<EmployeeUserDto>) -> EmployeeDto {
    EmployeeDto {
        id: record.id,
        user_id: record.user_id,
        nip: record.nip,
        nuptk: record.nuptk,
        employment_type_id: record.employment_type_id,
        employment_type: record.employment_type,
        user,
        positions: record.positions,
    }
}
