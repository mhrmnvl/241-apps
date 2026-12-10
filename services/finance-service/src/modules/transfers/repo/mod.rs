pub(super) mod cash_repo;
pub(super) mod fund_repo;

use chrono::NaiveDate;
use platform_core::pagination::SortOrder;
use uuid::Uuid;

use crate::modules::transfers::dto::TransferSortBy;
use crate::shared::enums::TransferStatus;

pub(super) struct ListTransfersFilter {
    pub limit: i64,
    pub offset: i64,
    pub sort_by: TransferSortBy,
    pub sort_order: SortOrder,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub status: Option<TransferStatus>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

pub(super) fn order_by_sql(sort_by: TransferSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (TransferSortBy::TransferDate, SortOrder::Asc) => "transfer_date ASC, id ASC",
        (TransferSortBy::TransferDate, SortOrder::Desc) => "transfer_date DESC, id ASC",
        (TransferSortBy::DocumentNumber, SortOrder::Asc) => "document_number ASC, id ASC",
        (TransferSortBy::DocumentNumber, SortOrder::Desc) => "document_number DESC, id ASC",
        (TransferSortBy::Amount, SortOrder::Asc) => "amount ASC, id ASC",
        (TransferSortBy::Amount, SortOrder::Desc) => "amount DESC, id ASC",
        (TransferSortBy::CreatedAt, SortOrder::Asc) => "created_at ASC, id ASC",
        (TransferSortBy::CreatedAt, SortOrder::Desc) => "created_at DESC, id ASC",
    }
}
