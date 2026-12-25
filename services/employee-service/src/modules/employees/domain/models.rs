use jiff::civil::Date;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::clients::account_provisioning::{AccountProfile, AccountRecord};
use crate::clients::profile_lookup::ProfileSummary;
use crate::modules::employee_positions::domain::EmployeePositionDto;
use crate::modules::employment_types::domain::EmploymentTypeDto;
use crate::modules::positions::domain::OfficialCode;

pub(crate) const READ_PERSONAL: &str = "employees.read-personal";

pub(crate) type ProfileResponseDto = AccountProfile;
pub(crate) type EmployeeAccountStatusDto = AccountRecord;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeProfileRefDto {
    pub name: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersonalDto {
    pub nik: String,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeUserDto {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub profile: Option<EmployeeProfileRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_id: Uuid,
    pub employment_type: EmploymentTypeDto,
    pub user: Option<EmployeeUserDto>,
    pub personal: Option<PersonalDto>,
    pub positions: Vec<EmployeePositionDto>,
}

impl EmployeeDto {
    pub(crate) fn for_reader(mut self, user: &AuthenticatedUser) -> Self {
        self.personal = self
            .personal
            .filter(|_| assert_permissions(user, &[READ_PERSONAL]).is_ok());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NamedTotalDto {
    pub name: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeSummaryDto {
    pub active_total: i64,
    pub by_employment_type: Vec<NamedTotalDto>,
    pub by_position_category: Vec<NamedTotalDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeePublicLeadershipDto {
    pub user_id: Uuid,
    pub position_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeePublicSummaryDto {
    pub total_employees: i64,
    pub teacher_count: i64,
    pub staff_count: i64,
    pub leadership: Vec<EmployeePublicLeadershipDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeDirectoryDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub positions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeRefDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeNumbersDto {
    pub nip: Option<String>,
    pub nuptk: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeIdByUserDto {
    pub employee_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeExistsDto {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OfficialDto {
    pub code: OfficialCode,
    pub employee_id: Uuid,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PublicSummaryPositionRow {
    pub employee_id: Uuid,
    pub user_id: Uuid,
    pub position_name: String,
    pub is_principal: bool,
    pub category_code: String,
}

pub(crate) fn attach_profile(
    record: EmployeeRecord,
    profile: Option<ProfileSummary>,
) -> EmployeeDto {
    let (user, personal) = profile
        .map(|profile| {
            let user = EmployeeUserDto {
                id: profile.user_id,
                username: profile.username,
                is_active: profile.is_active,
                profile: Some(EmployeeProfileRefDto {
                    name: profile.name,
                    gender: profile.gender,
                }),
            };
            let personal = PersonalDto {
                nik: profile.nik,
                birth_place: profile.birth_place,
                birth_date: profile.birth_date,
                email: profile.email,
                phone: profile.phone,
            };
            (user, personal)
        })
        .unzip();
    EmployeeDto {
        id: record.id,
        user_id: record.user_id,
        nip: record.nip,
        nuptk: record.nuptk,
        employment_type_id: record.employment_type_id,
        employment_type: record.employment_type,
        user,
        personal,
        positions: record.positions,
    }
}
