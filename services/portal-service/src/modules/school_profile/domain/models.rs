use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::defaults::default_editorial;
use super::merge::merge_editorial_with_defaults;
use crate::platform::school_snapshot::{
    SchoolAcademicSnapshot, SchoolEmployeeSnapshot, SchoolIdentitySnapshot, SchoolLiveSnapshotDto,
    SchoolSnapshot, SchoolStudentSnapshot,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileHeroSlideDto {
    #[serde(default)]
    pub file_id: Option<Uuid>,
    #[serde(default)]
    pub built_in_src: Option<String>,
    pub title: String,
    #[serde(default)]
    pub caption: String,
    pub alt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileHeroDto {
    pub headline: String,
    pub description: String,
    pub primary_cta_label: String,
    pub primary_cta_url: String,
    pub slides: Vec<SchoolProfileHeroSlideDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileAccreditationDto {
    pub grade: String,
    #[serde(default)]
    pub certificate_number: Option<String>,
    #[serde(default)]
    pub year: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileAboutDto {
    #[serde(default)]
    pub principal_greeting_title: Option<String>,
    #[serde(default)]
    pub principal_greeting_body: Option<String>,
    #[serde(default)]
    pub principal_photo_file_id: Option<Uuid>,
    #[serde(default)]
    pub history: Option<String>,
    #[serde(default)]
    pub vision: Option<String>,
    #[serde(default)]
    pub missions: Vec<String>,
    #[serde(default)]
    pub service_hours: Option<String>,
    #[serde(default)]
    pub accreditation: Option<SchoolProfileAccreditationDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileHighlightDto {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileEditorialDto {
    pub hero: SchoolProfileHeroDto,
    pub about: SchoolProfileAboutDto,
    #[serde(default)]
    pub highlights: Vec<SchoolProfileHighlightDto>,
    #[serde(default)]
    pub gravity_pills: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminSchoolProfileDto {
    pub draft: Option<SchoolProfileEditorialDto>,
    pub published: Option<SchoolProfileEditorialDto>,
    pub defaults: SchoolProfileEditorialDto,
    pub live_snapshot: SchoolLiveSnapshotDto,
    pub has_unpublished_changes: bool,
    pub published_at: Option<Timestamp>,
    pub draft_updated_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicSchoolProfileDto {
    pub editorial: SchoolProfileEditorialDto,
    pub identity: Option<SchoolIdentitySnapshot>,
    pub academic: Option<SchoolAcademicSnapshot>,
    pub employee: Option<SchoolEmployeeSnapshot>,
    pub student: Option<SchoolStudentSnapshot>,
    pub synced_at: Timestamp,
}

#[derive(Debug, Clone)]
pub(crate) struct SchoolProfileRecord {
    pub id: Uuid,
    pub published: Option<Value>,
    pub draft: Option<Value>,
    pub published_at: Option<Timestamp>,
    pub draft_updated_at: Option<Timestamp>,
}

pub(crate) fn to_admin_dto(
    row: Option<&SchoolProfileRecord>,
    live_snapshot: SchoolSnapshot,
) -> AdminSchoolProfileDto {
    let draft = row
        .and_then(|r| r.draft.as_ref())
        .map(|val| merge_editorial_with_defaults(Some(val)));
    let published = row
        .and_then(|r| r.published.as_ref())
        .map(|val| merge_editorial_with_defaults(Some(val)));
    let has_unpublished_changes = row.is_some_and(|r| r.draft.is_some());
    AdminSchoolProfileDto {
        draft,
        published,
        defaults: default_editorial(),
        live_snapshot,
        has_unpublished_changes,
        published_at: row.and_then(|r| r.published_at),
        draft_updated_at: row.and_then(|r| r.draft_updated_at),
    }
}

pub(crate) fn to_public_dto(
    row: Option<&SchoolProfileRecord>,
    snapshot: SchoolSnapshot,
) -> PublicSchoolProfileDto {
    let editorial = merge_editorial_with_defaults(row.and_then(|r| r.published.as_ref()));
    PublicSchoolProfileDto {
        editorial,
        identity: snapshot.identity,
        academic: snapshot.academic,
        employee: snapshot.employee,
        student: snapshot.student,
        synced_at: snapshot.synced_at,
    }
}
