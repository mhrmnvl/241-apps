use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::enums::{ParentRelation, UserGender};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplicationParentRequest {
    pub relation: ParentRelation,
    pub name: String,
    #[serde(default)]
    pub nik: Option<String>,
    #[serde(default)]
    pub birth_place: Option<String>,
    #[serde(default)]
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
pub struct UpdateApplicationAchievementRequest {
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
pub struct UpdateApplicationScholarshipRequest {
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
pub struct UpdateMyApplicationRequest {
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub gender: Option<UserGender>,
    #[serde(default)]
    pub birth_place: Option<String>,
    #[serde(default)]
    pub birth_date: Option<String>,
    #[serde(default)]
    pub nik: Option<String>,
    #[serde(default)]
    pub nisn: Option<String>,
    #[serde(default)]
    pub religion_id: Option<Uuid>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub child_order: Option<i32>,
    #[serde(default)]
    pub sibling_count: Option<i32>,
    #[serde(default)]
    pub street: Option<String>,
    #[serde(default)]
    pub rt: Option<String>,
    #[serde(default)]
    pub rw: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub hobby: Option<String>,
    #[serde(default)]
    pub aspiration: Option<String>,
    #[serde(default)]
    pub financing_source_id: Option<Uuid>,
    #[serde(default)]
    pub disability_type_id: Option<Uuid>,
    #[serde(default)]
    pub special_need_id: Option<Uuid>,
    #[serde(default)]
    pub student_residence_id: Option<Uuid>,
    #[serde(default)]
    pub travel_distance_id: Option<Uuid>,
    #[serde(default)]
    pub travel_time_id: Option<Uuid>,
    #[serde(default)]
    pub transportation_id: Option<Uuid>,
    #[serde(default)]
    pub province_code: Option<String>,
    #[serde(default)]
    pub regency_code: Option<String>,
    #[serde(default)]
    pub district_code: Option<String>,
    #[serde(default)]
    pub village_code: Option<String>,
    #[serde(default)]
    pub previous_school_name: Option<String>,
    #[serde(default)]
    pub previous_school_npsn: Option<String>,
    #[serde(default)]
    pub previous_school_address: Option<String>,
    #[serde(default)]
    pub graduation_year: Option<i32>,
    #[serde(default)]
    pub parents: Option<Vec<UpdateApplicationParentRequest>>,
    #[serde(default)]
    pub achievements: Option<Vec<UpdateApplicationAchievementRequest>>,
    #[serde(default)]
    pub scholarships: Option<Vec<UpdateApplicationScholarshipRequest>>,
}
