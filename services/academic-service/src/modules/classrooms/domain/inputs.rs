use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_CODE_CHARS: usize = 20;
pub(crate) const MAX_NAME_CHARS: usize = 100;
pub(crate) const MIN_CAPACITY: i32 = 1;
pub(crate) const MAX_CAPACITY: i32 = 100;
pub(crate) const MAX_BY_IDS: usize = 500;
pub(crate) const DEFAULT_CONTEXT_SUBJECT_LIMIT: i64 = 100;
pub(crate) const MIN_CONTEXT_SUBJECT_LIMIT: i64 = 1;
pub(crate) const MAX_CONTEXT_SUBJECT_LIMIT: i64 = 200;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateClassroomInput {
    pub academic_year_id: Uuid,
    pub grade_id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub capacity: i32,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateClassroom {
    pub academic_year_id: Uuid,
    pub grade_id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub capacity: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateClassroomInput {
    pub academic_year_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub code: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub name: PatchField<String>,
    pub capacity: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateClassroom {
    pub academic_year_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub code: Option<String>,
    pub name: PatchField<String>,
    pub capacity: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CopyClassroomsInput {
    pub source_academic_year_id: Uuid,
    pub target_academic_year_id: Uuid,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ClassroomListFilter<'a> {
    pub academic_year_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub search: Option<&'a str>,
    pub is_active: Option<bool>,
}

fn validate_code(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "classroomCode"));
    }
    if trimmed.chars().count() > MAX_CODE_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "classroomCode")
            .with("max", MAX_CODE_CHARS));
    }
    Ok(trimmed.to_owned())
}

fn validate_optional_name(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "classroomName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_patch_name(field: PatchField<String>) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > MAX_NAME_CHARS
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "classroomName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(normalized)
}

fn validate_capacity(capacity: i32) -> Result<i32, AppError> {
    if !(MIN_CAPACITY..=MAX_CAPACITY).contains(&capacity) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "classroomCapacity")
            .with("min", MIN_CAPACITY)
            .with("max", MAX_CAPACITY));
    }
    Ok(capacity)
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

pub(crate) fn clamp_subject_limit(limit: Option<i64>) -> i64 {
    limit
        .unwrap_or(DEFAULT_CONTEXT_SUBJECT_LIMIT)
        .clamp(MIN_CONTEXT_SUBJECT_LIMIT, MAX_CONTEXT_SUBJECT_LIMIT)
}

impl CreateClassroomInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateClassroom, AppError> {
        Ok(ValidatedCreateClassroom {
            academic_year_id: self.academic_year_id,
            grade_id: self.grade_id,
            code: validate_code(&self.code)?,
            name: validate_optional_name(self.name)?,
            capacity: validate_capacity(self.capacity)?,
            is_active: self.is_active.unwrap_or(true),
        })
    }
}

impl UpdateClassroomInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateClassroom, AppError> {
        Ok(ValidatedUpdateClassroom {
            academic_year_id: self.academic_year_id,
            grade_id: self.grade_id,
            code: self.code.as_deref().map(validate_code).transpose()?,
            name: validate_patch_name(self.name)?,
            capacity: self.capacity.map(validate_capacity).transpose()?,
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
    fn validates_classroom_create_patch_and_limits() -> TestResult {
        let created = CreateClassroomInput {
            academic_year_id: Uuid::new_v4(),
            grade_id: Uuid::new_v4(),
            code: "  VII-A  ".to_owned(),
            name: Some("   ".to_owned()),
            capacity: 30,
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.code, "VII-A");
        assert_eq!(created.name, None);
        assert!(created.is_active);

        let cleared: UpdateClassroomInput = serde_json::from_str(r#"{"name":null}"#)?;
        assert_eq!(cleared.validate()?.name, PatchField::Clear);

        let blank_set: UpdateClassroomInput = serde_json::from_str(r#"{"name":"  "}"#)?;
        assert_eq!(blank_set.validate()?.name, PatchField::Clear);

        let unchanged: UpdateClassroomInput = serde_json::from_str(r#"{"capacity":40}"#)?;
        let validated_u = unchanged.validate()?;
        assert_eq!(validated_u.name, PatchField::Unchanged);
        assert_eq!(validated_u.capacity, Some(40));

        assert_eq!(clamp_subject_limit(None), 100);
        assert_eq!(clamp_subject_limit(Some(0)), 1);
        assert_eq!(clamp_subject_limit(Some(500)), 200);

        let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&too_many).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
