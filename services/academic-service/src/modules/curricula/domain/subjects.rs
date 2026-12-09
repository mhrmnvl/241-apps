use std::collections::HashSet;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MIN_HOURS_PER_WEEK: i32 = 1;
pub(crate) const MAX_HOURS_PER_WEEK: i32 = 10;
pub(crate) const DEFAULT_HOURS_PER_WEEK: i32 = 2;
pub(crate) const MIN_PASSING_SCORE: i32 = 0;
pub(crate) const MAX_PASSING_SCORE: i32 = 100;
pub(crate) const DEFAULT_PASSING_SCORE: i32 = 75;
pub(crate) const MAX_BULK_ITEMS: usize = 500;
pub(crate) const MAX_PASSING_SCORE_QUERIES: usize = 500;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumRefDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumSubjectSummaryDto {
    pub id: Uuid,
    pub curriculum_id: Uuid,
    pub subject_id: Uuid,
    pub hours_per_week: i32,
    pub passing_score: i32,
    pub subject: CurriculumSubjectRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumSubjectDto {
    pub id: Uuid,
    pub curriculum_id: Uuid,
    pub subject_id: Uuid,
    pub hours_per_week: i32,
    pub passing_score: i32,
    pub curriculum: CurriculumRefDto,
    pub subject: CurriculumSubjectRefDto,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedCurriculumSubjects {
    pub items: Vec<CurriculumSubjectDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkCreateCurriculumSubjectsResultDto {
    pub created: i64,
    pub skipped: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCurriculumSubjectInput {
    pub curriculum_id: Uuid,
    pub subject_id: Uuid,
    pub hours_per_week: Option<i32>,
    pub passing_score: Option<i32>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ValidatedCreateCurriculumSubject {
    pub curriculum_id: Uuid,
    pub subject_id: Uuid,
    pub hours_per_week: i32,
    pub passing_score: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkCreateCurriculumSubjectsInput {
    pub items: Vec<CreateCurriculumSubjectInput>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCurriculumSubjectInput {
    pub curriculum_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub hours_per_week: Option<i32>,
    pub passing_score: Option<i32>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ValidatedUpdateCurriculumSubject {
    pub curriculum_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub hours_per_week: Option<i32>,
    pub passing_score: Option<i32>,
}

#[expect(
    clippy::struct_field_names,
    reason = "query triple maps to gradeId, academicYearId, and subjectId"
)]
#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PassingScoreQuery {
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub subject_id: Uuid,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolvedPassingScoreDto {
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub subject_id: Uuid,
    pub passing_score: i32,
}

fn validate_hours_per_week(value: i32) -> Result<i32, AppError> {
    if !(MIN_HOURS_PER_WEEK..=MAX_HOURS_PER_WEEK).contains(&value) {
        return Err(AppError::bad_request(format!(
            "Jam per minggu harus antara {MIN_HOURS_PER_WEEK} dan {MAX_HOURS_PER_WEEK}"
        )));
    }
    Ok(value)
}

fn validate_passing_score(value: i32) -> Result<i32, AppError> {
    if !(MIN_PASSING_SCORE..=MAX_PASSING_SCORE).contains(&value) {
        return Err(AppError::bad_request(format!(
            "KKM harus antara {MIN_PASSING_SCORE} dan {MAX_PASSING_SCORE}"
        )));
    }
    Ok(value)
}

impl CreateCurriculumSubjectInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateCurriculumSubject, AppError> {
        let hours = validate_hours_per_week(self.hours_per_week.unwrap_or(DEFAULT_HOURS_PER_WEEK))?;
        let score = validate_passing_score(self.passing_score.unwrap_or(DEFAULT_PASSING_SCORE))?;
        Ok(ValidatedCreateCurriculumSubject {
            curriculum_id: self.curriculum_id,
            subject_id: self.subject_id,
            hours_per_week: hours,
            passing_score: score,
        })
    }
}

impl BulkCreateCurriculumSubjectsInput {
    pub(crate) fn validate(self) -> Result<Vec<ValidatedCreateCurriculumSubject>, AppError> {
        if self.items.is_empty() {
            return Err(AppError::bad_request(
                "Daftar mata pelajaran kurikulum tidak boleh kosong",
            ));
        }
        if self.items.len() > MAX_BULK_ITEMS {
            return Err(AppError::bad_request(format!(
                "Maksimal {MAX_BULK_ITEMS} item per permintaan bulk"
            )));
        }
        self.items
            .into_iter()
            .map(CreateCurriculumSubjectInput::validate)
            .collect()
    }
}

impl UpdateCurriculumSubjectInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateCurriculumSubject, AppError> {
        Ok(ValidatedUpdateCurriculumSubject {
            curriculum_id: self.curriculum_id,
            subject_id: self.subject_id,
            hours_per_week: self
                .hours_per_week
                .map(validate_hours_per_week)
                .transpose()?,
            passing_score: self.passing_score.map(validate_passing_score).transpose()?,
        })
    }
}

pub(crate) fn validate_passing_score_queries(
    queries: &[PassingScoreQuery],
) -> Result<Vec<PassingScoreQuery>, AppError> {
    if queries.len() > MAX_PASSING_SCORE_QUERIES {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_PASSING_SCORE_QUERIES} kueri KKM per permintaan"
        )));
    }
    let mut seen = HashSet::with_capacity(queries.len());
    let mut unique = Vec::with_capacity(queries.len());
    for &query in queries {
        if seen.insert(query) {
            unique.push(query);
        }
    }
    Ok(unique)
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_curriculum_subject_ranges_bulk_and_queries() -> TestResult {
        let valid = CreateCurriculumSubjectInput {
            curriculum_id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
            hours_per_week: None,
            passing_score: None,
        }
        .validate()?;
        assert_eq!(valid.hours_per_week, 2);
        assert_eq!(valid.passing_score, 75);

        let bad_hours = CreateCurriculumSubjectInput {
            curriculum_id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
            hours_per_week: Some(0),
            passing_score: Some(75),
        }
        .validate();
        assert_eq!(
            bad_hours.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let empty_bulk = BulkCreateCurriculumSubjectsInput { items: Vec::new() }.validate();
        assert_eq!(
            empty_bulk.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let q = PassingScoreQuery {
            grade_id: Uuid::new_v4(),
            academic_year_id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
        };
        assert_eq!(validate_passing_score_queries(&[q, q])?.len(), 1);
        let over: Vec<PassingScoreQuery> = (0..501).map(|_| q).collect();
        assert_eq!(
            validate_passing_score_queries(&over)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
