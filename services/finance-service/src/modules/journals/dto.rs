use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::ledger::{PostedJournal, PostedJournalLine};
use crate::shared::enums::{JournalSourceType, JournalStatus};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) enum JournalSortBy {
    #[default]
    EntryDate,
    EntryNumber,
    CreatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListJournalsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<JournalSortBy>,
    pub sort_order: Option<SortOrder>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub source_type: Option<JournalSourceType>,
    pub status: Option<JournalStatus>,
    pub fund_id: Option<Uuid>,
    pub account_id: Option<Uuid>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualJournalLineRequest {
    pub account_id: Uuid,
    #[serde(default)]
    pub fund_id: Option<Uuid>,
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub debit: i64,
    #[serde(default)]
    pub credit: i64,
    #[serde(default)]
    pub memo: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostManualJournalRequest {
    pub entry_date: Date,
    pub description: String,
    pub lines: Vec<ManualJournalLineRequest>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OpeningBalanceLineRequest {
    pub account_id: Uuid,
    #[serde(default)]
    pub fund_id: Option<Uuid>,
    #[serde(default)]
    pub debit: i64,
    #[serde(default)]
    pub credit: i64,
    #[serde(default)]
    pub memo: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostOpeningBalanceRequest {
    pub entry_date: Date,
    pub description: String,
    pub lines: Vec<OpeningBalanceLineRequest>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReverseJournalRequest {
    pub reason: String,
    #[serde(default)]
    pub reversal_date: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JournalLineDto {
    pub id: Uuid,
    pub line_order: i32,
    pub account_id: Uuid,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub debit: i64,
    pub credit: i64,
    pub memo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JournalEntryDto {
    pub id: Uuid,
    pub entry_number: String,
    pub entry_date: Date,
    pub description: String,
    pub source_type: JournalSourceType,
    pub source_id: Option<Uuid>,
    pub source_ref: Option<String>,
    pub status: JournalStatus,
    pub reverses_entry_id: Option<Uuid>,
    pub reversed_by_entry_id: Option<Uuid>,
    pub created_by_id: Uuid,
    pub created_by_name: Option<String>,
    pub created_at: Timestamp,
    pub lines: Vec<JournalLineDto>,
}

actor_names!(JournalEntryDto { created_by_id => created_by_name });

impl From<PostedJournalLine> for JournalLineDto {
    fn from(line: PostedJournalLine) -> Self {
        Self {
            id: line.id,
            line_order: line.line_order,
            account_id: line.account_id,
            fund_id: line.fund_id,
            category_id: line.category_id,
            debit: line.debit,
            credit: line.credit,
            memo: line.memo,
        }
    }
}

impl From<PostedJournal> for JournalEntryDto {
    fn from(entry: PostedJournal) -> Self {
        Self {
            id: entry.id,
            entry_number: entry.entry_number,
            entry_date: entry.entry_date,
            description: entry.description,
            source_type: entry.source_type,
            source_id: entry.source_id,
            source_ref: entry.source_ref,
            status: entry.status,
            reverses_entry_id: entry.reverses_entry_id,
            reversed_by_entry_id: entry.reversed_by_entry_id,
            created_by_id: entry.created_by_id,
            created_by_name: None,
            created_at: entry.created_at,
            lines: entry.lines.into_iter().map(JournalLineDto::from).collect(),
        }
    }
}
