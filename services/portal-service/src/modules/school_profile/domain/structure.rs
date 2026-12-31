use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::editorial::trim_bounds;

const MAX_ROLES: usize = 12;
const MAX_NEEDS: usize = 12;
const MAX_ROLES_ON_LOWER_LEVEL: usize = 4;
const TOP_LEVEL: i32 = 1;
const LOWEST_LEVEL: i32 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileRoleDto {
    pub id: String,
    pub name: String,
    pub duty: String,
    pub level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileNeedDto {
    pub label: String,
    pub role_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileStructureDto {
    #[serde(default)]
    pub roles: Vec<SchoolProfileRoleDto>,
    #[serde(default)]
    pub needs: Vec<SchoolProfileNeedDto>,
}

fn validate_role(role: &SchoolProfileRoleDto) -> Result<SchoolProfileRoleDto, AppError> {
    if !(TOP_LEVEL..=LOWEST_LEVEL).contains(&role.level) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "roleLevel")
            .with("min", TOP_LEVEL)
            .with("max", LOWEST_LEVEL));
    }
    Ok(SchoolProfileRoleDto {
        id: trim_bounds(&role.id, 1, 64, "roleId")?,
        name: trim_bounds(&role.name, 1, 80, "roleName")?,
        duty: trim_bounds(&role.duty, 1, 300, "roleDuty")?,
        level: role.level,
    })
}

fn validate_need(need: &SchoolProfileNeedDto) -> Result<SchoolProfileNeedDto, AppError> {
    Ok(SchoolProfileNeedDto {
        label: trim_bounds(&need.label, 1, 60, "needLabel")?,
        role_id: trim_bounds(&need.role_id, 1, 64, "roleId")?,
    })
}

fn check_levels(roles: &[SchoolProfileRoleDto]) -> Result<(), AppError> {
    let count_on = |level| roles.iter().filter(|role| role.level == level).count();
    if count_on(TOP_LEVEL) != 1 {
        return Err(AppError::bad_request("ONE_TOP_ROLE_REQUIRED"));
    }
    if (TOP_LEVEL + 1..=LOWEST_LEVEL).any(|level| count_on(level) > MAX_ROLES_ON_LOWER_LEVEL) {
        return Err(
            AppError::bad_request("TOO_MANY_ROLES_ON_LEVEL").with("max", MAX_ROLES_ON_LOWER_LEVEL)
        );
    }
    Ok(())
}

pub(super) fn validate_structure(
    input: SchoolProfileStructureDto,
) -> Result<SchoolProfileStructureDto, AppError> {
    let SchoolProfileStructureDto { roles, needs } = input;
    if roles.len() > MAX_ROLES {
        return Err(AppError::bad_request("TOO_MANY_ROLES").with("max", MAX_ROLES));
    }
    if needs.len() > MAX_NEEDS {
        return Err(AppError::bad_request("TOO_MANY_NEEDS").with("max", MAX_NEEDS));
    }
    let roles = roles
        .iter()
        .map(validate_role)
        .collect::<Result<Vec<_>, _>>()?;
    let needs = needs
        .iter()
        .map(validate_need)
        .collect::<Result<Vec<_>, _>>()?;
    let ids: HashSet<&str> = roles.iter().map(|role| role.id.as_str()).collect();
    if ids.len() != roles.len() {
        return Err(AppError::bad_request("DUPLICATE_ROLE_IDS"));
    }
    if !roles.is_empty() {
        check_levels(&roles)?;
    }
    if let Some(need) = needs
        .iter()
        .find(|need| !ids.contains(need.role_id.as_str()))
    {
        return Err(AppError::bad_request("NEED_ROLE_NOT_FOUND").with("need", &need.label));
    }
    Ok(SchoolProfileStructureDto { roles, needs })
}
