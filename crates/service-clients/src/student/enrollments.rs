use std::collections::HashMap;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use super::{
    ClassroomEnrollmentCount, EnrollmentSearchQuery, EnrollmentSummary, RolloverCounts,
    StudentClient,
};
use crate::provider::with_query;
use crate::{MAX_BATCH_IDS, fetch_in_batches};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CountByClassrooms {
    classroom_ids: Vec<Uuid>,
    semester_id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CountBySemesters {
    semester_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemesterCount {
    semester_id: Uuid,
    count: i64,
}

impl StudentClient {
    pub async fn enrollment(&self, id: Uuid) -> Result<Option<EnrollmentSummary>, AppError> {
        self.provider
            .get_nested(&format!("/student-enrollments/summary/{id}"))
            .await
    }

    pub async fn active_enrollment(
        &self,
        student_id: Uuid,
        semester_id: Option<Uuid>,
    ) -> Result<Option<EnrollmentSummary>, AppError> {
        let path = with_query(
            &format!("/student-enrollments/active/by-student/{student_id}"),
            &[("semesterId", semester_id.map(|id| id.to_string()))],
        );
        self.provider.get_nested(&path).await
    }

    pub async fn enrollments_of_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        limit: Option<i64>,
        with_personal_data: bool,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        let path = with_query(
            &format!("/student-enrollments/by-classroom/{classroom_id}"),
            &[
                ("semesterId", semester_id.map(|id| id.to_string())),
                ("limit", limit.map(|limit| limit.to_string())),
                (
                    "includePersonalData",
                    with_personal_data.then(|| "true".to_owned()),
                ),
            ],
        );
        self.provider.get_nested(&path).await
    }

    pub async fn enrollments_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.provider
            .by_ids_nested("/student-enrollments/by-ids", ids)
            .await
    }

    pub async fn search_enrollments(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<EnrollmentSummary>, AppError> {
        self.provider
            .post_nested("/student-enrollments/search", query)
            .await
    }

    pub async fn count_active(&self, ids: &[Uuid]) -> Result<i64, AppError> {
        self.provider
            .count_by_ids("/student-enrollments/count-active", ids)
            .await
    }

    pub async fn count_by_classrooms(
        &self,
        classroom_ids: &[Uuid],
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomEnrollmentCount>, AppError> {
        fetch_in_batches(classroom_ids, MAX_BATCH_IDS, |classroom_ids| {
            let body = CountByClassrooms {
                classroom_ids,
                semester_id,
            };
            self.provider
                .post("/student-enrollments/count-by-classrooms", body)
        })
        .await
    }

    pub async fn count_by_classroom(&self, classroom_id: Uuid) -> Result<i64, AppError> {
        self.provider
            .count(&format!(
                "/student-enrollments/count-by-classroom/{classroom_id}"
            ))
            .await
    }

    pub async fn count_by_semester(&self, semester_id: Uuid) -> Result<i64, AppError> {
        self.provider
            .count(&format!(
                "/student-enrollments/count-by-semester/{semester_id}"
            ))
            .await
    }

    pub async fn count_by_semesters(
        &self,
        semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError> {
        let counts: Vec<SemesterCount> =
            fetch_in_batches(semester_ids, MAX_BATCH_IDS, |semester_ids| {
                self.provider.post(
                    "/student-enrollments/count-by-semesters",
                    CountBySemesters { semester_ids },
                )
            })
            .await?;
        Ok(counts
            .into_iter()
            .map(|row| (row.semester_id, row.count))
            .collect())
    }

    pub async fn rollover(
        &self,
        source_semester_id: Uuid,
        target_semester_id: Uuid,
        classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError> {
        let body = json!({
            "sourceSemesterId": source_semester_id,
            "targetSemesterId": target_semester_id,
            "classroomIdMap": classroom_id_map,
        });
        self.provider
            .post_bulk("/student-enrollments/rollover", body)
            .await
    }
}
