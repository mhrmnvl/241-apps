use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::patch::PatchField;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::content::table::PublicationDto;
use crate::shared::content::text::{validate_line, validate_paragraphs};
use crate::shared::visibility::ContentStatus;

const MAX_TITLE: usize = 200;
const MAX_BODY: usize = 6000;
const MAX_ALT_TEXT: usize = 300;
const MAX_STUDENT_NAME: usize = 100;
const MAX_CLASS_NAME: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum WorkKind {
    Poem,
    Calligraphy,
    ShortStory,
    ScienceProject,
    Drawing,
    BookReview,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkAdminDto {
    pub id: Uuid,
    pub kind: WorkKind,
    pub title: String,
    pub body: Option<String>,
    pub image_file_id: Option<Uuid>,
    pub image_alt_text: Option<String>,
    pub student_name: String,
    pub class_name: String,
    #[serde(flatten)]
    pub publication: PublicationDto,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkDto {
    pub id: Uuid,
    pub kind: WorkKind,
    pub title: String,
    pub body: Option<String>,
    pub image_url: Option<String>,
    pub image_alt_text: Option<String>,
    pub student_name: String,
    pub class_name: String,
    pub published_at: Timestamp,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateWorkRequest {
    pub kind: WorkKind,
    pub title: String,
    pub body: Option<String>,
    pub image_file_id: Option<Uuid>,
    pub image_alt_text: Option<String>,
    pub student_name: String,
    pub class_name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateWorkRequest {
    pub version: i32,
    pub kind: Option<WorkKind>,
    pub title: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub body: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub image_file_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub image_alt_text: PatchField<String>,
    pub student_name: Option<String>,
    pub class_name: Option<String>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub kind: Option<WorkKind>,
    pub status: Option<ContentStatus>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicWorkListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub kind: Option<WorkKind>,
}

pub(crate) struct WorkImage {
    pub file_id: Uuid,
    pub alt_text: String,
}

pub(crate) struct WorkFields {
    pub kind: WorkKind,
    pub title: String,
    pub body: Option<String>,
    pub image: Option<WorkImage>,
    pub student_name: String,
    pub class_name: String,
}

impl CreateWorkRequest {
    pub(crate) fn validate(self) -> Result<WorkFields, AppError> {
        let title = validate_line(&self.title, MAX_TITLE, "workTitle")?;
        let body = match self.body.filter(|body| !body.trim().is_empty()) {
            Some(body) => Some(validate_paragraphs(&body, MAX_BODY, "workBody")?),
            None => None,
        };
        let alt_text = self.image_alt_text.unwrap_or_default();
        let image = match self.image_file_id {
            Some(file_id) => Some(WorkImage {
                file_id,
                alt_text: validate_line(&alt_text, MAX_ALT_TEXT, "workImageAltText")?,
            }),
            None => None,
        };
        if body.is_none() && image.is_none() {
            return Err(AppError::bad_request("WORK_CONTENT_REQUIRED"));
        }
        Ok(WorkFields {
            kind: self.kind,
            title,
            body,
            image,
            student_name: validate_line(&self.student_name, MAX_STUDENT_NAME, "studentName")?,
            class_name: validate_line(&self.class_name, MAX_CLASS_NAME, "className")?,
        })
    }
}

fn patched<T>(patch: PatchField<T>, current: Option<T>) -> Option<T> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(value) => Some(value),
    }
}

impl UpdateWorkRequest {
    pub(crate) fn merge_into(self, current: WorkAdminDto) -> CreateWorkRequest {
        let image_file_id = patched(self.image_file_id, current.image_file_id);
        let same_image = image_file_id == current.image_file_id;
        let current_alt_text = current.image_alt_text.filter(|_| same_image);
        CreateWorkRequest {
            kind: self.kind.unwrap_or(current.kind),
            title: self.title.unwrap_or(current.title),
            body: patched(self.body, current.body),
            image_file_id,
            image_alt_text: patched(self.image_alt_text, current_alt_text),
            student_name: self.student_name.unwrap_or(current.student_name),
            class_name: self.class_name.unwrap_or(current.class_name),
        }
    }
}
