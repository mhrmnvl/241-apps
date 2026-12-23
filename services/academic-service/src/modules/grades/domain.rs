use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_NAME_CHARS: usize = 50;
pub(crate) const MIN_LEVEL: i32 = 1;
pub(crate) const MAX_LEVEL: i32 = 15;
pub(crate) const MAX_BY_IDS: usize = 200;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeDto {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeSummaryDto {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateGradeInput {
    pub level: i32,
    pub name: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateGradeInput {
    pub level: Option<i32>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedGrades {
    pub items: Vec<GradeDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeAcademicYearGradeRefDto {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeAcademicYearYearRefDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeAcademicYearCurriculumRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeAcademicYearDto {
    pub id: Uuid,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub curriculum_id: Uuid,
    pub grade: GradeAcademicYearGradeRefDto,
    pub academic_year: GradeAcademicYearYearRefDto,
    pub curricula: GradeAcademicYearCurriculumRefDto,
}

#[expect(
    clippy::struct_field_names,
    reason = "JSON wire payload requires gradeId, academicYearId, and curriculumId"
)]
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssignCurriculumInput {
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub curriculum_id: Uuid,
}

fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "gradeName"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "gradeName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(trimmed.to_owned())
}

fn validate_level(level: i32) -> Result<i32, AppError> {
    if !(MIN_LEVEL..=MAX_LEVEL).contains(&level) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "gradeLevel")
            .with("min", 1)
            .with("max", 15));
    }
    Ok(level)
}

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_BY_IDS));
    }
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

impl CreateGradeInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.level = validate_level(self.level)?;
        self.name = validate_name(&self.name)?;
        self.is_active = Some(self.is_active.unwrap_or(true));
        Ok(self)
    }
}

impl UpdateGradeInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.level = self.level.map(validate_level).transpose()?;
        if let Some(raw) = self.name {
            self.name = Some(validate_name(&raw)?);
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_grade_level_name_and_batch_limit() -> TestResult {
        let created = CreateGradeInput {
            level: 7,
            name: "  VII  ".to_owned(),
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.name, "VII");
        assert_eq!(created.is_active, Some(true));

        for bad_level in [0, 16] {
            let bad = CreateGradeInput {
                level: bad_level,
                name: "X".to_owned(),
                is_active: Some(true),
            };
            assert_eq!(
                bad.validate().err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }

        let too_long = UpdateGradeInput {
            level: None,
            name: Some("a".repeat(51)),
            is_active: None,
        };
        assert_eq!(
            too_long.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&too_many).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
