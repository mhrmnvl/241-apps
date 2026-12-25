use std::collections::HashMap;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::employee_lookup::EmployeeLookupPort;
use crate::platform::profile_lookup::{ProfileLookupPort, ProfileSummary};
use crate::platform::student_lookup::StudentLookupPort;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileNameDto {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserRefDto {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub profile: UserProfileNameDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmployeePersonRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub user: Option<UserRefDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub user: Option<UserRefDto>,
}

fn to_user_ref(profile: &ProfileSummary) -> UserRefDto {
    UserRefDto {
        id: profile.user_id,
        username: profile.username.clone(),
        is_active: profile.is_active,
        profile: UserProfileNameDto {
            name: profile.name.clone(),
        },
    }
}

pub async fn resolve_employee_refs(
    employee_ids: &[Uuid],
    employee_lookup: &dyn EmployeeLookupPort,
    profile_lookup: &dyn ProfileLookupPort,
) -> Result<HashMap<Uuid, EmployeePersonRef>, AppError> {
    if employee_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let employees = employee_lookup.list_employees_by_ids(employee_ids).await?;
    if employees.is_empty() {
        return Ok(HashMap::new());
    }
    let user_ids: Vec<Uuid> = employees.iter().map(|employee| employee.user_id).collect();
    let profiles = profile_lookup.find_by_user_ids(&user_ids).await?;
    let mut resolved = HashMap::with_capacity(employees.len());
    for employee in employees {
        let user = profiles.get(&employee.user_id).map(to_user_ref);
        resolved.insert(
            employee.id,
            EmployeePersonRef {
                id: employee.id,
                user_id: employee.user_id,
                nip: employee.nip,
                user,
            },
        );
    }
    Ok(resolved)
}

pub async fn resolve_student_refs(
    student_ids: &[Uuid],
    student_lookup: &dyn StudentLookupPort,
    profile_lookup: &dyn ProfileLookupPort,
) -> Result<HashMap<Uuid, StudentPersonRef>, AppError> {
    if student_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let students = student_lookup.list_students_by_ids(student_ids).await?;
    if students.is_empty() {
        return Ok(HashMap::new());
    }
    let user_ids: Vec<Uuid> = students.iter().map(|student| student.user_id).collect();
    let profiles = profile_lookup.find_by_user_ids(&user_ids).await?;
    let mut resolved = HashMap::with_capacity(students.len());
    for student in students {
        let user = profiles.get(&student.user_id).map(to_user_ref);
        resolved.insert(
            student.id,
            StudentPersonRef {
                id: student.id,
                user_id: student.user_id,
                nis: student.nis,
                user,
            },
        );
    }
    Ok(resolved)
}
