pub(in crate::modules::circulation) mod create_loan;
pub(in crate::modules::circulation) mod get_loan;
pub(in crate::modules::circulation) mod list_histories;
pub(in crate::modules::circulation) mod list_loans;
pub(in crate::modules::circulation) mod return_loan;

pub use create_loan::CreateLoanInput;
pub use return_loan::ReturnLoanInput;
