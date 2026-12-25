use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{StudentDto, StudentStatus};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentOptionDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: Option<String>,
    pub username: String,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub nis: String,
    pub nisn: String,
    pub status: StudentStatus,
    pub grade_id: Option<Uuid>,
    pub grade_name: Option<String>,
    pub is_active: bool,
}

impl From<StudentDto> for StudentOptionDto {
    fn from(student: StudentDto) -> Self {
        let (name, gender) = student
            .user
            .profile
            .map_or((None, None), |profile| (profile.name, profile.gender));
        Self {
            id: student.id,
            user_id: student.user_id,
            name,
            username: student.user.username,
            gender,
            nis: student.nis,
            nisn: student.nisn,
            status: student.status,
            grade_id: student.grade_id,
            grade_name: student.grade.map(|grade| grade.name),
            is_active: student.user.is_active,
        }
    }
}
