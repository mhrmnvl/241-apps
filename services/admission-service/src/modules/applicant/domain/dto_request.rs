use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::enums::ParentRelation;
use platform_core::gender::UserGender;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateApplicationParentRequest {
    pub relation: ParentRelation,
    pub name: String,
    #[serde(default)]
    pub nik: Option<String>,
    #[serde(default)]
    pub birth_place: Option<String>,
    #[serde(default)]
    #[schema(format = Date)]
    pub birth_date: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub occupation_id: Option<Uuid>,
    #[serde(default)]
    pub education_id: Option<Uuid>,
    #[serde(default)]
    pub income_range_id: Option<Uuid>,
    #[serde(default)]
    pub life_status_id: Option<Uuid>,
    #[serde(default)]
    pub domicile_id: Option<Uuid>,
    #[serde(default)]
    pub residence_id: Option<Uuid>,
    #[serde(default)]
    pub same_address_as_student: Option<bool>,
    #[serde(default)]
    pub street: Option<String>,
    #[serde(default)]
    pub rt: Option<String>,
    #[serde(default)]
    pub rw: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub province_code: Option<String>,
    #[serde(default)]
    pub regency_code: Option<String>,
    #[serde(default)]
    pub district_code: Option<String>,
    #[serde(default)]
    pub village_code: Option<String>,
    #[serde(default)]
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateApplicationAchievementRequest {
    pub year: i32,
    pub competition_name: String,
    pub competition_field_id: Uuid,
    #[serde(default)]
    pub organizer: Option<String>,
    pub competition_level_id: Uuid,
    pub rank: String,
    #[serde(default)]
    pub file_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateApplicationScholarshipRequest {
    pub year: i32,
    pub category_id: Uuid,
    pub scholarship_name: String,
    pub provider_name: String,
    pub provider_type_id: Uuid,
    #[serde(default)]
    pub duration: Option<String>,
    #[serde(default)]
    pub kip_number: Option<String>,
    #[serde(default)]
    pub amount: Option<i64>,
    #[serde(default)]
    pub file_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateMyApplicationRequest {
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub nickname: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<UserGender>)]
    pub gender: PatchField<UserGender>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub birth_place: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>, format = Date)]
    pub birth_date: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub nik: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub nisn: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub religion_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub phone: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub child_order: PatchField<i32>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub sibling_count: PatchField<i32>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub street: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub rt: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub rw: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub postal_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub hobby: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub aspiration: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub financing_source_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub disability_type_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub special_need_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub student_residence_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub travel_distance_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub travel_time_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub transportation_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub province_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub regency_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub district_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub village_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub previous_school_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub previous_school_npsn: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub previous_school_address: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub graduation_year: PatchField<i32>,
    #[serde(default)]
    pub parents: Option<Vec<UpdateApplicationParentRequest>>,
    #[serde(default)]
    pub achievements: Option<Vec<UpdateApplicationAchievementRequest>>,
    #[serde(default)]
    pub scholarships: Option<Vec<UpdateApplicationScholarshipRequest>>,
}
