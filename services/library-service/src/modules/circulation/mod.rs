pub mod domain;
pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::LibraryState;

pub use dto::ListLoansFilter;
pub use use_cases::borrow_copy::{BorrowCopyInput, borrow_copy};
pub use use_cases::list_loans::{PagedLoans, get_loan, list_loans};
pub use use_cases::manage_fines::{
    PagedFines, WaiveFineInput, collected_fines, list_fines, pay_fine, waive_fine,
};
pub use use_cases::mark_lost::{MarkLostInput, mark_loan_lost};
pub use use_cases::renew_loan::renew_loan;
pub use use_cases::return_loan::{ReturnByCodeInput, ReturnLoanInput, return_by_code, return_loan};

pub(crate) fn router() -> Router<LibraryState> {
    http::router()
}
