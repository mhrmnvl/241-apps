mod bulk_update_subjects;
mod subjects;

use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) use bulk_update_subjects::{
    BulkUpdateCurriculumSubjectsRequest, BulkUpdateCurriculumSubjectsResultDto,
    CurriculumSubjectChange,
};
pub(crate) use subjects::{
    BulkCreateCurriculumSubjectsInput, BulkCreateCurriculumSubjectsResultDto,
    CreateCurriculumSubjectInput, CurriculumRefDto, CurriculumSubjectDto, CurriculumSubjectRefDto,
    CurriculumSubjectSummaryDto, DEFAULT_PASSING_SCORE, PagedCurriculumSubjects, PassingScoreQuery,
    ResolvedPassingScoreDto, UpdateCurriculumSubjectInput, ValidatedCreateCurriculumSubject,
    ValidatedUpdateCurriculumSubject, validate_passing_score_queries,
};

pub(crate) const MAX_CURRICULUM_NAME_CHARS: usize = 100;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumAcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumCountDto {
    pub grade_academic_years: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub is_active: bool,
    pub academic_year: CurriculumAcademicYearRefDto,
    #[serde(rename = "_count")]
    pub count: CurriculumCountDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurriculumDetailDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub is_active: bool,
    pub academic_year: CurriculumAcademicYearRefDto,
    #[serde(rename = "_count")]
    pub count: CurriculumCountDto,
    pub curriculum_subjects: Vec<CurriculumSubjectSummaryDto>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedCurricula {
    pub items: Vec<CurriculumDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCurriculumInput {
    pub academic_year_id: Uuid,
    pub name: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateCurriculum {
    pub academic_year_id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCurriculumInput {
    pub academic_year_id: Option<Uuid>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateCurriculum {
    pub academic_year_id: Option<Uuid>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

fn validate_curriculum_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "curriculumName"));
    }
    if trimmed.chars().count() > MAX_CURRICULUM_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "curriculumName")
            .with("max", MAX_CURRICULUM_NAME_CHARS));
    }
    Ok(trimmed.to_owned())
}

impl CreateCurriculumInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateCurriculum, AppError> {
        Ok(ValidatedCreateCurriculum {
            academic_year_id: self.academic_year_id,
            name: validate_curriculum_name(&self.name)?,
            is_active: self.is_active.unwrap_or(true),
        })
    }
}

impl UpdateCurriculumInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateCurriculum, AppError> {
        Ok(ValidatedUpdateCurriculum {
            academic_year_id: self.academic_year_id,
            name: self
                .name
                .as_deref()
                .map(validate_curriculum_name)
                .transpose()?,
            is_active: self.is_active,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_curriculum_create_and_update_inputs() -> TestResult {
        let year_id = Uuid::new_v4();
        let created = CreateCurriculumInput {
            academic_year_id: year_id,
            name: "  Kurikulum Merdeka  ".to_owned(),
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.name, "Kurikulum Merdeka");
        assert!(created.is_active);

        let blank = CreateCurriculumInput {
            academic_year_id: year_id,
            name: "   ".to_owned(),
            is_active: Some(false),
        }
        .validate();
        assert_eq!(
            blank.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let too_long = UpdateCurriculumInput {
            academic_year_id: None,
            name: Some("K".repeat(101)),
            is_active: None,
        }
        .validate();
        assert_eq!(
            too_long.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
