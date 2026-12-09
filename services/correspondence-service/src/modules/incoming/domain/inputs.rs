use chrono::NaiveDate;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::incoming::domain::enums::{DispositionStatus, IncomingLetterUrgency};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateIncomingLetterInput {
    pub origin_letter_number: String,
    pub letter_date: NaiveDate,
    pub received_date: Option<NaiveDate>,
    pub sender_name: String,
    pub subject: String,
    pub urgency: Option<IncomingLetterUrgency>,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateIncomingLetterInput {
    pub origin_letter_number: Option<String>,
    pub letter_date: Option<NaiveDate>,
    pub received_date: Option<NaiveDate>,
    pub sender_name: Option<String>,
    pub subject: Option<String>,
    pub urgency: Option<IncomingLetterUrgency>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub summary: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDispositionInput {
    pub assignee_user_id: Uuid,
    pub assignee_name: Option<String>,
    pub assignee_position: Option<String>,
    pub instruction: String,
    pub due_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDispositionInput {
    pub instruction: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<NaiveDate>)]
    pub due_date: PatchField<NaiveDate>,
    pub status: Option<DispositionStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub completion_note: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateIncoming {
    pub agenda_year: i32,
    pub origin_letter_number: String,
    pub letter_date: NaiveDate,
    pub received_date: NaiveDate,
    pub sender_name: String,
    pub subject: String,
    pub urgency: IncomingLetterUrgency,
    pub summary: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateIncoming {
    pub origin_letter_number: Option<String>,
    pub letter_date: Option<NaiveDate>,
    pub received_date: Option<NaiveDate>,
    pub sender_name: Option<String>,
    pub subject: Option<String>,
    pub urgency: Option<IncomingLetterUrgency>,
    pub summary: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateDisposition {
    pub instruction: Option<String>,
    pub due_date: PatchField<NaiveDate>,
    pub status: Option<DispositionStatus>,
    pub completion_note: PatchField<String>,
}
