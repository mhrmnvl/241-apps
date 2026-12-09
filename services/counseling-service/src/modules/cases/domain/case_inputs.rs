use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::cases::domain::enums::{CaseCategory, CaseSource, CaseStatus};
use crate::modules::cases::domain::{require_text, trim_opt};

const MAX_TITLE_CHARS: usize = 200;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCaseInput {
    pub student_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub category: CaseCategory,
    pub source: CaseSource,
    pub title: String,
    pub summary: Option<String>,
    pub status: Option<CaseStatus>,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub opened_on: Option<NaiveDate>,
    pub closed_on: Option<NaiveDate>,
    pub incident_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCaseInput {
    pub category: Option<CaseCategory>,
    pub source: Option<CaseSource>,
    pub title: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub summary: PatchField<String>,
    pub status: Option<CaseStatus>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub assigned_counselor_user_id: PatchField<Uuid>,
    pub opened_on: Option<NaiveDate>,
    #[serde(default)]
    #[schema(value_type = Option<NaiveDate>)]
    pub closed_on: PatchField<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SyncCaseIncidentsInput {
    pub incident_ids: Vec<Uuid>,
}

impl CreateCaseInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.title = require_text(&self.title, "Judul kasus", Some(MAX_TITLE_CHARS))?;
        self.summary = trim_opt(self.summary);
        Ok(self)
    }
}

impl UpdateCaseInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.title {
            self.title = Some(require_text(&raw, "Judul kasus", Some(MAX_TITLE_CHARS))?);
        }
        self.summary = self.summary.normalize();
        Ok(self)
    }
}
