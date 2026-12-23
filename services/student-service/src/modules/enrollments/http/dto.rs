use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::enrollments::domain::EnrollmentStatus;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListEnrollmentsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub status: Option<EnrollmentStatus>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActiveEnrollmentQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ByClassroomQuery {
    pub semester_id: Option<Uuid>,
    pub limit: Option<i64>,
    pub include_personal_data: Option<bool>,
}
