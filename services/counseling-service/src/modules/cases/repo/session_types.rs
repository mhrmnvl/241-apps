use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::cases::domain::{CreateSessionInput, SessionMethod};

pub(in crate::modules::cases) struct NewSession<'a> {
    pub session_date: Date,
    pub session_time: Option<&'a str>,
    pub method: SessionMethod,
    pub location: Option<&'a str>,
    pub attendees_summary: Option<&'a str>,
    pub confidential_notes: &'a str,
    pub assessment: Option<&'a str>,
    pub action_plan: Option<&'a str>,
    pub next_follow_up_date: Option<Date>,
    pub counselor_user_id: Uuid,
}

impl<'a> NewSession<'a> {
    pub(in crate::modules::cases) fn from_input(
        input: &'a CreateSessionInput,
        counselor_user_id: Uuid,
    ) -> Self {
        Self {
            session_date: input.session_date,
            session_time: input.session_time.as_deref(),
            method: input.method,
            location: input.location.as_deref(),
            attendees_summary: input.attendees_summary.as_deref(),
            confidential_notes: &input.confidential_notes,
            assessment: input.assessment.as_deref(),
            action_plan: input.action_plan.as_deref(),
            next_follow_up_date: input.next_follow_up_date,
            counselor_user_id,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::cases) struct SessionRecordRow {
    pub id: Uuid,
    pub case_id: Uuid,
    pub session_date: jiff_sqlx::Date,
    pub session_time: Option<String>,
    pub method: String,
    pub location: Option<String>,
    pub attendees_summary: Option<String>,
    pub confidential_notes: String,
    pub assessment: Option<String>,
    pub action_plan: Option<String>,
    pub next_follow_up_date: Option<jiff_sqlx::Date>,
    pub counselor_user_id: Uuid,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(in crate::modules::cases) struct SessionRecord {
    pub id: Uuid,
    pub case_id: Uuid,
    pub session_date: Date,
    pub session_time: Option<String>,
    pub method: SessionMethod,
    pub location: Option<String>,
    pub attendees_summary: Option<String>,
    pub confidential_notes: String,
    pub assessment: Option<String>,
    pub action_plan: Option<String>,
    pub next_follow_up_date: Option<Date>,
    pub counselor_user_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<SessionRecordRow> for SessionRecord {
    type Error = AppError;

    fn try_from(row: SessionRecordRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            case_id: row.case_id,
            session_date: row.session_date.to_jiff(),
            session_time: row.session_time,
            method: SessionMethod::from_db(&row.method)?,
            location: row.location,
            attendees_summary: row.attendees_summary,
            confidential_notes: row.confidential_notes,
            assessment: row.assessment,
            action_plan: row.action_plan,
            next_follow_up_date: row.next_follow_up_date.map(jiff_sqlx::Date::to_jiff),
            counselor_user_id: row.counselor_user_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}
