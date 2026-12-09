use chrono::NaiveDate;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

pub const MAX_BULK_STUDENTS: usize = 1_000;
pub const MAX_BULK_HELD: usize = 1_000;
pub const MAX_CERTIFICATE_NO_LEN: usize = 100;
pub const MAX_HOLD_REASON_LEN: usize = 1_000;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateStudentGraduationInput {
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<String>,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStudentGraduationInput {
    pub student_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub graduation_date: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub certificate_no: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkGraduationStudentInput {
    pub student_id: Uuid,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkGraduationHeldStudentInput {
    pub student_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkGraduateInput {
    pub graduation_date: Option<String>,
    pub students: Vec<BulkGraduationStudentInput>,
    #[serde(default)]
    pub held: Vec<BulkGraduationHeldStudentInput>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListGraduationsFilter {
    pub academic_year_id: Option<Uuid>,
    pub search: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateGraduation {
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<NaiveDate>,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateGraduation {
    pub student_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub graduation_date: PatchField<NaiveDate>,
    pub certificate_no: PatchField<String>,
    pub note: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedBulkStudent {
    pub student_id: Uuid,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedBulkHold {
    pub student_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedBulkGraduate {
    pub graduation_date: Option<NaiveDate>,
    pub students: Vec<ValidatedBulkStudent>,
    pub held: Vec<ValidatedBulkHold>,
}
