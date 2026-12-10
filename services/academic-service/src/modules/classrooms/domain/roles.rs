use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::context::{ClassroomContextStructureDto, ClassroomContextSupervisorDto};

#[expect(
    clippy::struct_field_names,
    reason = "request payload maps to classroomId, employeeId, and semesterId"
)]
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateClassroomSupervisorInput {
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
}

#[expect(
    clippy::struct_field_names,
    reason = "patch payload maps to classroomId, employeeId, and semesterId"
)]
#[derive(Debug, Clone, Copy, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateClassroomSupervisorInput {
    pub classroom_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
}

#[expect(
    clippy::struct_field_names,
    reason = "filter fields map to classroomId, employeeId, and semesterId"
)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ClassroomSupervisorListFilter {
    pub classroom_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedClassroomSupervisors {
    pub items: Vec<ClassroomContextSupervisorDto>,
    pub total: i64,
}

#[expect(
    clippy::struct_field_names,
    reason = "request payload maps to classroomId, semesterId, and officer student IDs"
)]
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateClassroomStructureInput {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub president_id: Option<Uuid>,
    pub vice_president_id: Option<Uuid>,
    pub secretary_id: Option<Uuid>,
    pub treasurer_id: Option<Uuid>,
}

#[expect(
    clippy::struct_field_names,
    reason = "patch payload maps to classroomId, semesterId, and officer student IDs"
)]
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateClassroomStructureInput {
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub president_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub vice_president_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub secretary_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub treasurer_id: PatchField<Uuid>,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ClassroomStructureListFilter {
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedClassroomStructures {
    pub items: Vec<ClassroomContextStructureDto>,
    pub total: i64,
}

#[expect(
    clippy::struct_field_names,
    reason = "officer slots represent student foreign keys"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OfficerIds {
    pub president_id: Option<Uuid>,
    pub vice_president_id: Option<Uuid>,
    pub secretary_id: Option<Uuid>,
    pub treasurer_id: Option<Uuid>,
}

fn merge_patch_uuid(current: Option<Uuid>, patch: &PatchField<Uuid>) -> Option<Uuid> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(value) => Some(*value),
    }
}

impl OfficerIds {
    pub(crate) fn from_create(input: &CreateClassroomStructureInput) -> Self {
        Self {
            president_id: input.president_id,
            vice_president_id: input.vice_president_id,
            secretary_id: input.secretary_id,
            treasurer_id: input.treasurer_id,
        }
    }

    pub(crate) fn merge_patch(self, input: &UpdateClassroomStructureInput) -> Self {
        Self {
            president_id: merge_patch_uuid(self.president_id, &input.president_id),
            vice_president_id: merge_patch_uuid(self.vice_president_id, &input.vice_president_id),
            secretary_id: merge_patch_uuid(self.secretary_id, &input.secretary_id),
            treasurer_id: merge_patch_uuid(self.treasurer_id, &input.treasurer_id),
        }
    }

    pub(crate) fn validate_distinct(self) -> Result<Self, AppError> {
        let mut seen = HashSet::with_capacity(4);
        for id in [
            self.president_id,
            self.vice_president_id,
            self.secretary_id,
            self.treasurer_id,
        ]
        .into_iter()
        .flatten()
        {
            if !seen.insert(id) {
                return Err(AppError::bad_request(
                    "Satu siswa tidak dapat memegang lebih dari satu jabatan dalam struktur kelas yang sama",
                ));
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;
    use serde_json::json;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_distinct_officers_and_patch_field_swap() -> TestResult {
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();
        let s3 = Uuid::new_v4();
        let s4 = Uuid::new_v4();

        let dup = OfficerIds {
            president_id: Some(s1),
            vice_president_id: Some(s1),
            secretary_id: None,
            treasurer_id: None,
        }
        .validate_distinct();
        assert_eq!(
            dup.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let current = OfficerIds {
            president_id: Some(s1),
            vice_president_id: Some(s2),
            secretary_id: Some(s3),
            treasurer_id: Some(s4),
        };
        let swap: UpdateClassroomStructureInput = serde_json::from_value(json!({
            "presidentId": null,
            "vicePresidentId": s1
        }))?;
        let merged = current.merge_patch(&swap).validate_distinct()?;
        assert_eq!(merged.president_id, None);
        assert_eq!(merged.vice_president_id, Some(s1));
        assert_eq!(merged.secretary_id, Some(s3));
        assert_eq!(merged.treasurer_id, Some(s4));

        let clash: UpdateClassroomStructureInput = serde_json::from_value(json!({
            "vicePresidentId": s1
        }))?;
        assert_eq!(
            current
                .merge_patch(&clash)
                .validate_distinct()
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
