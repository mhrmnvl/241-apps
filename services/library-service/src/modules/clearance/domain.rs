use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ClearanceStatus {
    Clear,
    Blocked,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BorrowerClearance {
    pub borrower_user_id: Uuid,
    pub status: ClearanceStatus,
    pub active_loan_count: i64,
    pub overdue_loan_count: i64,
    pub unpaid_fine_count: i64,
    pub unpaid_fine_total_rupiah: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomStudentClearance {
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub nis: Option<String>,
    pub name: Option<String>,
    pub status: ClearanceStatus,
    pub active_loan_count: i64,
    pub overdue_loan_count: i64,
    pub unpaid_fine_count: i64,
    pub unpaid_fine_total_rupiah: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomClearanceReport {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub total_students: usize,
    pub clear_count: usize,
    pub blocked_count: usize,
    pub students: Vec<ClassroomStudentClearance>,
}

pub(crate) fn evaluate_clearance(
    borrower_user_id: Uuid,
    active_loan_count: i64,
    overdue_loan_count: i64,
    unpaid_fine_count: i64,
    unpaid_fine_total_rupiah: i64,
) -> BorrowerClearance {
    let status = if active_loan_count == 0 && unpaid_fine_count == 0 {
        ClearanceStatus::Clear
    } else {
        ClearanceStatus::Blocked
    };
    BorrowerClearance {
        borrower_user_id,
        status,
        active_loan_count,
        overdue_loan_count,
        unpaid_fine_count,
        unpaid_fine_total_rupiah,
    }
}
