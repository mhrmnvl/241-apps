use std::hash::Hash;

use jiff::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;
use service_kit::error::AppError;
use service_kit::stored_as_text;
use sqlx::postgres::PgRow;
use sqlx::{AssertSqlSafe, Decode, Encode, FromRow, PgExecutor, Postgres, Type};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::visibility::ContentStatus;

stored_as_text!(ContentStatus);

#[derive(Debug, Clone, Copy)]
pub(crate) enum ContentTable {
    EmployeeMessages,
    Stories,
    Works,
}

impl ContentTable {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::EmployeeMessages => "portal_employee_messages",
            Self::Stories => "portal_stories",
            Self::Works => "portal_works",
        }
    }

    pub(crate) fn not_found(self) -> AppError {
        match self {
            Self::EmployeeMessages => AppError::not_found("EMPLOYEE_MESSAGE_NOT_FOUND"),
            Self::Stories => AppError::not_found("STORY_NOT_FOUND"),
            Self::Works => AppError::not_found("WORK_NOT_FOUND"),
        }
    }

    pub(crate) fn not_deleted(self) -> AppError {
        match self {
            Self::EmployeeMessages => AppError::bad_request("EMPLOYEE_MESSAGE_NOT_DELETED"),
            Self::Stories => AppError::bad_request("STORY_NOT_DELETED"),
            Self::Works => AppError::bad_request("WORK_NOT_DELETED"),
        }
    }
}

pub(crate) trait ContentRow: for<'r> FromRow<'r, PgRow> + Send + Unpin {
    const TABLE: ContentTable;
    const COLUMNS: &'static str;
}

pub(crate) trait ContentKind:
    Copy
    + Eq
    + Hash
    + Serialize
    + DeserializeOwned
    + Send
    + Sync
    + Unpin
    + Type<Postgres>
    + for<'q> Encode<'q, Postgres>
    + for<'r> Decode<'r, Postgres>
    + 'static
{
    const ALL: &'static [Self];
}

#[derive(FromRow)]
pub(crate) struct PublicationRow {
    status: ContentStatus,
    published_at: Option<jiff_sqlx::Timestamp>,
    scheduled_at: Option<jiff_sqlx::Timestamp>,
    version: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    deleted_at: Option<jiff_sqlx::Timestamp>,
}

impl PublicationRow {
    pub(crate) const fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicationDto {
    pub status: ContentStatus,
    pub published_at: Option<Timestamp>,
    pub scheduled_at: Option<Timestamp>,
    pub version: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl From<PublicationRow> for PublicationDto {
    fn from(row: PublicationRow) -> Self {
        Self {
            status: row.status,
            published_at: row.published_at.map(Into::into),
            scheduled_at: row.scheduled_at.map(Into::into),
            version: row.version,
            created_at: row.created_at.into(),
            updated_at: row.updated_at.into(),
            deleted_at: row.deleted_at.map(Into::into),
        }
    }
}

pub(crate) async fn find_by_id<'e, R: ContentRow>(
    executor: impl PgExecutor<'e>,
    id: Uuid,
) -> Result<R, AppError> {
    let sql = format!(
        "SELECT {} FROM {} WHERE id = $1",
        R::COLUMNS,
        R::TABLE.name()
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?
        .ok_or_else(|| R::TABLE.not_found())
}
