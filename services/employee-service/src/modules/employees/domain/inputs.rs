use jiff::civil::Date;
use platform_core::gender::UserGender;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateEmployeeInput {
    pub username: Option<String>,
    pub password: Option<String>,
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    #[schema(format = Date)]
    pub birth_date: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_id: Uuid,
    pub position_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateEmployeeInput {
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub nip: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub nuptk: PatchField<String>,
    pub employment_type_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateEmployeeProfileInput {
    pub name: Option<String>,
    pub nik: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    #[schema(format = Date)]
    pub birth_date: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeIdsInput {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListEmployeesFilter {
    pub search: Option<String>,
    pub employment_type_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub position_category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateEmployee {
    pub username: String,
    pub password: String,
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_id: Uuid,
    pub position_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateEmployee {
    pub nip: PatchField<String>,
    pub nuptk: PatchField<String>,
    pub employment_type_id: Option<Uuid>,
}
