use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::EmployeeDto;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeOptionDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: Option<String>,
    pub username: Option<String>,
    pub nip: Option<String>,
    pub is_active: bool,
}

impl From<EmployeeDto> for EmployeeOptionDto {
    fn from(employee: EmployeeDto) -> Self {
        let user = employee.user;
        Self {
            id: employee.id,
            user_id: employee.user_id,
            is_active: user.as_ref().is_some_and(|user| user.is_active),
            username: user.as_ref().map(|user| user.username.clone()),
            name: user
                .and_then(|user| user.profile)
                .map(|profile| profile.name),
            nip: employee.nip,
        }
    }
}
