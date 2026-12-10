use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::person_refs::UserProfileNameDto;

pub(crate) const MAX_NAME_CHARS: usize = 100;
pub(crate) const MAX_CODE_CHARS: usize = 20;
pub(crate) const MAX_BY_IDS: usize = 200;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectCountDto {
    pub teaching_assignments: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectAssignmentClassroomDto {
    pub id: Uuid,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectAssignmentEmployeeUserDto {
    pub profile: UserProfileNameDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectAssignmentEmployeeDto {
    pub nip: Option<String>,
    pub user: Option<SubjectAssignmentEmployeeUserDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectTeachingAssignmentDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom: SubjectAssignmentClassroomDto,
    pub employee: SubjectAssignmentEmployeeDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
    #[serde(rename = "_count")]
    pub count: SubjectCountDto,
    pub teaching_assignments: Vec<SubjectTeachingAssignmentDto>,
}

impl SubjectDto {
    pub(crate) fn from_record(record: SubjectRecordDto) -> Self {
        Self {
            id: record.id,
            code: record.code,
            name: record.name,
            count: SubjectCountDto {
                teaching_assignments: 0,
            },
            teaching_assignments: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectRecordDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedSubjects {
    pub items: Vec<SubjectDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSubjectInput {
    pub name: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateSubject {
    pub name: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSubjectInput {
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub code: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateSubject {
    pub name: Option<String>,
    pub code: PatchField<String>,
}

fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(
            "Nama mata pelajaran tidak boleh kosong",
        ));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request(format!(
            "Nama mata pelajaran maksimal {MAX_NAME_CHARS} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn validate_optional_code(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_CODE_CHARS {
        return Err(AppError::bad_request(format!(
            "Kode mata pelajaran maksimal {MAX_CODE_CHARS} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_patch_code(field: PatchField<String>) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > MAX_CODE_CHARS
    {
        return Err(AppError::bad_request(format!(
            "Kode mata pelajaran maksimal {MAX_CODE_CHARS} karakter"
        )));
    }
    Ok(normalized)
}

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_BY_IDS} ID mata pelajaran per permintaan"
        )));
    }
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

impl CreateSubjectInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateSubject, AppError> {
        Ok(ValidatedCreateSubject {
            name: validate_name(&self.name)?,
            code: validate_optional_code(self.code)?,
        })
    }
}

impl UpdateSubjectInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateSubject, AppError> {
        Ok(ValidatedUpdateSubject {
            name: self.name.as_deref().map(validate_name).transpose()?,
            code: validate_patch_code(self.code)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_subject_create_patch_and_ids_batch() -> TestResult {
        let created = CreateSubjectInput {
            name: "  Matematika  ".to_owned(),
            code: Some("   ".to_owned()),
        }
        .validate()?;
        assert_eq!(created.name, "Matematika");
        assert_eq!(created.code, None);

        let cleared: UpdateSubjectInput = serde_json::from_str(r#"{"code":null}"#)?;
        assert_eq!(cleared.validate()?.code, PatchField::Clear);

        let blank: UpdateSubjectInput = serde_json::from_str(r#"{"code":"  "}"#)?;
        assert_eq!(blank.validate()?.code, PatchField::Clear);

        let unchanged: UpdateSubjectInput = serde_json::from_str(r#"{"name":"Fiqih"}"#)?;
        let validated = unchanged.validate()?;
        assert_eq!(validated.name.as_deref(), Some("Fiqih"));
        assert_eq!(validated.code, PatchField::Unchanged);

        let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&too_many).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
