use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentUserProfileRefDto {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentUserRefDto {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub profile: Option<AssessmentUserProfileRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentEmployeeRefDto {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AssessmentUserRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentTeachingAssignmentRefDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub passing_score: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<AssessmentSubjectRefDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classroom: Option<AssessmentClassroomRefDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<AssessmentEmployeeRefDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentItemCountDto {
    pub student_scores: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum GradingStatus {
    NoStudents,
    NotStarted,
    InProgress,
    Completed,
}

impl GradingStatus {
    pub(crate) const fn of(graded: i64, students: i64) -> Self {
        if students == 0 {
            Self::NoStudents
        } else if graded >= students {
            Self::Completed
        } else if graded > 0 {
            Self::InProgress
        } else {
            Self::NotStarted
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentItemDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teaching_assignment: Option<AssessmentTeachingAssignmentRefDto>,
    #[serde(rename = "_count", skip_serializing_if = "Option::is_none")]
    pub count: Option<AssessmentItemCountDto>,
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub assessment_date: Option<Date>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graded_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grading_status: Option<GradingStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentWeightDto {
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
}

#[cfg(test)]
mod tests {
    use super::GradingStatus;

    #[test]
    fn grading_status_follows_the_graded_students() {
        for (graded, students, expected) in [
            (0, 0, GradingStatus::NoStudents),
            (3, 0, GradingStatus::NoStudents),
            (0, 30, GradingStatus::NotStarted),
            (1, 30, GradingStatus::InProgress),
            (29, 30, GradingStatus::InProgress),
            (30, 30, GradingStatus::Completed),
            (31, 30, GradingStatus::Completed),
        ] {
            assert_eq!(
                GradingStatus::of(graded, students),
                expected,
                "{graded}/{students}"
            );
        }
    }
}
