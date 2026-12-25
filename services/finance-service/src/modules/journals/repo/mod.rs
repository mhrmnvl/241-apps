pub(super) mod reader;
pub(super) mod writer;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::journals::dto::{JournalEntryDto, JournalLineDto, JournalSortBy};
use crate::shared::enums::{JournalSourceType, JournalStatus};

pub(crate) struct ListJournalsFilter {
    pub limit: i64,
    pub offset: i64,
    pub sort_by: JournalSortBy,
    pub sort_order: SortOrder,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub source_type: Option<JournalSourceType>,
    pub status: Option<JournalStatus>,
    pub fund_id: Option<Uuid>,
    pub account_id: Option<Uuid>,
    pub search_pattern: Option<String>,
}

pub(crate) struct JournalHeader {
    pub entry_number: String,
    pub source_type: JournalSourceType,
    pub source_id: Option<Uuid>,
}

#[derive(FromRow)]
pub(super) struct EntryRow {
    pub id: Uuid,
    pub entry_number: String,
    pub entry_date: jiff_sqlx::Date,
    pub description: String,
    pub source_type: String,
    pub source_id: Option<Uuid>,
    pub source_ref: Option<String>,
    pub status: String,
    pub reverses_entry_id: Option<Uuid>,
    pub reversed_by_entry_id: Option<Uuid>,
    pub created_by_id: Uuid,
    pub created_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct LineRow {
    pub id: Uuid,
    pub journal_entry_id: Uuid,
    pub line_order: i32,
    pub account_id: Uuid,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub debit: i64,
    pub credit: i64,
    pub memo: Option<String>,
}

pub(super) fn build_dto(
    entry: EntryRow,
    lines: Vec<JournalLineDto>,
) -> Result<JournalEntryDto, AppError> {
    let source_type: JournalSourceType = entry
        .source_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid journal source_type: {err}")))?;
    let status: JournalStatus = entry
        .status
        .parse()
        .map_err(|err| AppError::internal(format!("invalid journal status: {err}")))?;
    Ok(JournalEntryDto {
        id: entry.id,
        entry_number: entry.entry_number,
        entry_date: entry.entry_date.to_jiff(),
        description: entry.description,
        source_type,
        source_id: entry.source_id,
        source_ref: entry.source_ref,
        status,
        reverses_entry_id: entry.reverses_entry_id,
        reversed_by_entry_id: entry.reversed_by_entry_id,
        created_by_id: entry.created_by_id,
        created_by_name: None,
        created_at: entry.created_at.to_jiff(),
        lines,
    })
}
