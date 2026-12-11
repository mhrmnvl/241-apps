use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use serde::Deserialize;
use sqlx::{PgPool, Postgres, Transaction};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::{CopyStatus, normalize_optional, require_non_empty};
use crate::modules::circulation::domain::{BookLoan, compute_due_date};
use crate::modules::circulation::repo::{commands, locks, queries};
use crate::modules::policy::domain::{BorrowerType, LibraryPolicy};
use crate::modules::policy::get_policy;
use crate::platform::employee_lookup::EmployeeLookupPort;
use crate::platform::student_lookup::StudentLookupPort;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BorrowCopyInput {
    pub copy_code: String,
    pub borrower_user_id: Uuid,
    pub borrower_type: BorrowerType,
    pub notes: Option<String>,
}

async fn verify_borrower(
    students: &dyn StudentLookupPort,
    employees: &dyn EmployeeLookupPort,
    borrower_user_id: Uuid,
    borrower_type: BorrowerType,
) -> Result<(), AppError> {
    match borrower_type {
        BorrowerType::Student => {
            let student = students
                .find_by_user_id(borrower_user_id)
                .await?
                .ok_or_else(|| {
                    AppError::bad_request_code("BORROWER_NOT_FOUND", "Data santri tidak ditemukan")
                })?;
            if student.status != "ACTIVE" {
                return Err(AppError::conflict(
                    "BORROWER_NOT_ACTIVE",
                    "Hanya santri berstatus aktif yang dapat meminjam buku",
                ));
            }
            Ok(())
        }
        BorrowerType::Employee => {
            employees
                .find_by_user_id(borrower_user_id)
                .await?
                .ok_or_else(|| {
                    AppError::bad_request_code("BORROWER_NOT_FOUND", "Data pegawai tidak ditemukan")
                })?;
            Ok(())
        }
    }
}

async fn check_borrower_eligibility(
    tx: &mut Transaction<'_, Postgres>,
    borrower_user_id: Uuid,
    policy: &LibraryPolicy,
    today: Date,
) -> Result<(), AppError> {
    let active_count = locks::count_active_loans(tx, borrower_user_id).await?;
    if active_count >= i64::from(policy.max_active_loans) {
        return Err(AppError::conflict(
            "LOAN_QUOTA_EXCEEDED",
            "Batas maksimal peminjaman aktif sudah tercapai",
        ));
    }
    if policy.block_borrow_on_overdue
        && locks::has_overdue_loan(tx, borrower_user_id, today).await?
    {
        return Err(AppError::conflict(
            "BORROWER_HAS_OVERDUE",
            "Peminjam masih memiliki pinjaman terlambat",
        ));
    }
    if policy.block_borrow_on_unpaid_fine && locks::has_unpaid_fine(tx, borrower_user_id).await? {
        return Err(AppError::conflict(
            "BORROWER_HAS_UNPAID_FINE",
            "Peminjam masih memiliki denda yang belum lunas",
        ));
    }
    Ok(())
}

pub async fn borrow_copy(
    pool: &PgPool,
    students: &dyn StudentLookupPort,
    employees: &dyn EmployeeLookupPort,
    tz: &TimeZone,
    issued_by: Uuid,
    input: BorrowCopyInput,
) -> Result<BookLoan, AppError> {
    let copy_code = require_non_empty(&input.copy_code, "Kode eksemplar")?;
    let notes = normalize_optional(input.notes);
    verify_borrower(
        students,
        employees,
        input.borrower_user_id,
        input.borrower_type,
    )
    .await?;
    let policy = get_policy(pool, input.borrower_type).await?;
    let now = Timestamp::now();
    let today = jakarta_date(now, tz);

    let mut tx = pool.begin().await?;
    locks::lock_borrower(&mut tx, input.borrower_user_id).await?;
    let locked = locks::lock_copy_by_code(&mut tx, &copy_code).await?;
    if locked.status != CopyStatus::Available.as_db() {
        return Err(AppError::conflict(
            "COPY_NOT_AVAILABLE",
            "Eksemplar tidak tersedia untuk dipinjam",
        ));
    }
    check_borrower_eligibility(&mut tx, input.borrower_user_id, &policy, today).await?;

    let due_date = compute_due_date(now, policy.loan_duration_days, tz);
    let loan_id = commands::insert_loan(
        &mut tx,
        commands::NewLoanRecord {
            copy_id: locked.id,
            borrower_user_id: input.borrower_user_id,
            borrower_type: input.borrower_type,
            borrowed_at: now,
            due_date,
            issued_by,
            notes: notes.as_deref(),
        },
    )
    .await?;
    commands::update_copy_state(&mut tx, locked.id, CopyStatus::Borrowed, None).await?;
    tx.commit().await?;

    queries::find_by_id(pool, loan_id, today).await
}
