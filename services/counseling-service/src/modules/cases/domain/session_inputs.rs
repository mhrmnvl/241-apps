use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::cases::domain::enums::SessionMethod;
use crate::modules::cases::domain::{check_len, require_text, trim_opt, validate_hh_mm};

const MAX_LOCATION_CHARS: usize = 150;
const MAX_ATTENDEES_CHARS: usize = 300;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSessionInput {
    pub session_date: NaiveDate,
    pub session_time: Option<String>,
    pub method: SessionMethod,
    pub location: Option<String>,
    pub attendees_summary: Option<String>,
    pub confidential_notes: String,
    pub assessment: Option<String>,
    pub action_plan: Option<String>,
    pub next_follow_up_date: Option<NaiveDate>,
    pub counselor_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSessionInput {
    pub session_date: Option<NaiveDate>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub session_time: PatchField<String>,
    pub method: Option<SessionMethod>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub location: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub attendees_summary: PatchField<String>,
    pub confidential_notes: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub assessment: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub action_plan: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<NaiveDate>)]
    pub next_follow_up_date: PatchField<NaiveDate>,
    pub counselor_user_id: Option<Uuid>,
}

impl CreateSessionInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.session_time = trim_opt(self.session_time)
            .map(|v| validate_hh_mm(&v))
            .transpose()?;
        self.location = trim_opt(self.location);
        if let Some(ref loc) = self.location {
            check_len(loc, "Lokasi sesi", MAX_LOCATION_CHARS)?;
        }
        self.attendees_summary = trim_opt(self.attendees_summary);
        if let Some(ref att) = self.attendees_summary {
            check_len(att, "Peserta sesi", MAX_ATTENDEES_CHARS)?;
        }
        self.confidential_notes = require_text(&self.confidential_notes, "Catatan rahasia", None)?;
        self.assessment = trim_opt(self.assessment);
        self.action_plan = trim_opt(self.action_plan);
        Ok(self)
    }
}

impl UpdateSessionInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.session_time = self.session_time.normalize();
        if let PatchField::Set(time) = self.session_time {
            self.session_time = PatchField::Set(validate_hh_mm(&time)?);
        }
        self.location = self.location.normalize();
        if let PatchField::Set(ref loc) = self.location {
            check_len(loc, "Lokasi sesi", MAX_LOCATION_CHARS)?;
        }
        self.attendees_summary = self.attendees_summary.normalize();
        if let PatchField::Set(ref att) = self.attendees_summary {
            check_len(att, "Peserta sesi", MAX_ATTENDEES_CHARS)?;
        }
        if let Some(raw) = self.confidential_notes {
            self.confidential_notes = Some(require_text(&raw, "Catatan rahasia", None)?);
        }
        self.assessment = self.assessment.normalize();
        self.action_plan = self.action_plan.normalize();
        Ok(self)
    }
}
