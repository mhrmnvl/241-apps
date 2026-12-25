use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub(crate) const READ_PERSONAL: &str = "students.read-personal";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PersonalDto {
    pub nik: String,
    pub birth_place: String,
    #[schema(format = Date)]
    pub birth_date: String,
    pub email: Option<String>,
    pub phone: Option<String>,
}

pub(crate) fn may_read_personal(user: &AuthenticatedUser) -> bool {
    assert_permissions(user, &[READ_PERSONAL]).is_ok()
}
