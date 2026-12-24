use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
pub use service_clients::student::EnrollmentSearchQuery;
use service_clients::student::{EnrollmentSummary, StudentOption, StudentOptionsQuery};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StudentStatusFilter {
    Active,
    Transferred,
    Dropped,
    Graduated,
}

impl StudentStatusFilter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Transferred => "TRANSFERRED",
            Self::Dropped => "DROPPED",
            Self::Graduated => "GRADUATED",
        }
    }

    fn from_provider(raw: &str) -> Result<Self, AppError> {
        [
            Self::Active,
            Self::Transferred,
            Self::Dropped,
            Self::Graduated,
        ]
        .into_iter()
        .find(|status| status.as_str() == raw)
        .ok_or_else(|| {
            tracing::error!(status = raw, "student-service returned an unknown status");
            AppError::service_unavailable("UPSTREAM_UNREADABLE")
        })
    }
}

#[derive(Debug, Default, Clone)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub status: Option<StudentStatusFilter>,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
}

impl From<&StudentSearchQuery> for StudentOptionsQuery {
    fn from(query: &StudentSearchQuery) -> Self {
        Self {
            search: query.search.clone(),
            status: query.status.map(|status| status.as_str().to_owned()),
            grade_id: query.grade_id,
            classroom_id: query.classroom_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentLookupRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub status: StudentStatusFilter,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub full_name: Option<String>,
}

impl TryFrom<StudentOption> for StudentLookupRef {
    type Error = AppError;

    fn try_from(student: StudentOption) -> Result<Self, Self::Error> {
        Ok(Self {
            id: student.id,
            user_id: student.user_id,
            nis: student.nis,
            nisn: student.nisn.unwrap_or_default(),
            status: StudentStatusFilter::from_provider(&student.status)?,
            grade_id: student.grade_id,
            grade_name: student.grade_name,
            full_name: student.name,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentEnrollmentRef {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub student_user_id: Option<Uuid>,
    #[serde(default)]
    pub student_nis: Option<String>,
    #[serde(default)]
    pub student_nisn: Option<String>,
    #[serde(default)]
    pub student_name: Option<String>,
}

impl From<EnrollmentSummary> for StudentEnrollmentRef {
    fn from(enrollment: EnrollmentSummary) -> Self {
        Self {
            id: enrollment.id,
            student_id: enrollment.student_id,
            classroom_id: enrollment.classroom_id,
            semester_id: enrollment.semester_id,
            status: enrollment.status,
            student_user_id: enrollment.student_user_id,
            student_nis: enrollment.student_nis,
            student_nisn: enrollment.student_nisn,
            student_name: enrollment.student_name,
        }
    }
}
