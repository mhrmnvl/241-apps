use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Jakarta;
use library_service::modules::catalog::domain::{AcquisitionSource, CopyCondition, CopyStatus};
use library_service::modules::catalog::{
    CreateCopyInput, CreateTitleInput, create_copy, create_title, find_copy_by_code,
    list_categories,
};
use library_service::modules::circulation::domain::{
    FineReason, FineStatus, LoanStatus, ReturnCondition, compute_due_date, compute_overdue_days,
    compute_overdue_fine,
};
use library_service::modules::circulation::{
    BorrowCopyInput, MarkLostInput, ReturnLoanInput, WaiveFineInput, borrow_copy, mark_loan_lost,
    pay_fine, renew_loan, return_by_code, return_loan, waive_fine,
};
use library_service::modules::policy::domain::BorrowerType;
use library_service::platform::employee_lookup::EmployeeLookupPort;
use library_service::platform::student_lookup::{
    ClassroomStudentRef, StudentByUser, StudentLookupPort, StudentSearchQuery, StudentSearchRef,
};
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct FakeStudents {
    statuses: HashMap<Uuid, String>,
}

#[async_trait]
impl StudentLookupPort for FakeStudents {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<StudentByUser>, AppError> {
        Ok(self.statuses.get(&user_id).map(|status| StudentByUser {
            student_id: user_id,
            status: status.clone(),
        }))
    }

    async fn search(&self, _query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError> {
        Ok(vec![])
    }

    async fn list_active_by_classroom(
        &self,
        _classroom_id: Uuid,
        _semester_id: Uuid,
    ) -> Result<Vec<ClassroomStudentRef>, AppError> {
        Ok(vec![])
    }
}

struct FakeEmployees {
    valid: Vec<Uuid>,
}

#[async_trait]
impl EmployeeLookupPort for FakeEmployees {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        Ok(self.valid.contains(&user_id).then_some(user_id))
    }

    async fn list_roster_user_ids(&self) -> Result<Vec<Uuid>, AppError> {
        Ok(self.valid.clone())
    }
}

async fn seed_copy(pool: &PgPool, code: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let cats = list_categories(pool).await?;
    let title = create_title(
        pool,
        CreateTitleInput {
            category_id: cats[0].id,
            title: format!("Judul {code}"),
            author: "Penulis".to_owned(),
            publisher: None,
            publish_year: Some(2026),
            isbn: None,
            ddc_code: None,
            shelf_location: None,
            language: None,
            description: None,
        },
    )
    .await?;
    let copy = create_copy(
        pool,
        title.id,
        CreateCopyInput {
            copy_code: code.to_owned(),
            condition: CopyCondition::Good,
            acquisition_source: AcquisitionSource::Purchase,
            acquired_at: None,
            notes: None,
        },
    )
    .await?;
    Ok(copy.id)
}

#[test]
fn domain_date_and_fine_math_respects_jakarta_midnight() -> TestResult {
    let borrow_utc = Utc
        .with_ymd_and_hms(2026, 12, 8, 23, 45, 0)
        .single()
        .ok_or("bad instant")?;
    let due = compute_due_date(borrow_utc, 7, Jakarta);
    assert_eq!(
        due,
        NaiveDate::from_ymd_opt(2026, 12, 16).ok_or("bad date")?
    );

    let return_wib_next = Utc
        .with_ymd_and_hms(2026, 12, 16, 17, 5, 0)
        .single()
        .ok_or("bad instant")?;
    let days = compute_overdue_days(due, return_wib_next, Jakarta);
    assert_eq!(days, 1);
    assert_eq!(compute_overdue_fine(days, 500), 500);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn borrow_rejects_inactive_student_and_enforces_concurrent_lock(pool: PgPool) -> TestResult {
    let _copy_id = seed_copy(&pool, "RACE-001").await?;
    let active_student = Uuid::new_v4();
    let graduated_student = Uuid::new_v4();
    let librarian = Uuid::new_v4();

    let students = Arc::new(FakeStudents {
        statuses: HashMap::from([
            (active_student, "ACTIVE".to_owned()),
            (graduated_student, "GRADUATED".to_owned()),
        ]),
    });
    let employees = Arc::new(FakeEmployees { valid: vec![] });

    let grad_err = borrow_copy(
        &pool,
        students.as_ref(),
        employees.as_ref(),
        Jakarta,
        librarian,
        BorrowCopyInput {
            copy_code: "RACE-001".to_owned(),
            borrower_user_id: graduated_student,
            borrower_type: BorrowerType::Student,
            notes: None,
        },
    )
    .await
    .err()
    .ok_or("expected graduated rejection")?;
    assert_eq!(grad_err.status_code(), axum::http::StatusCode::CONFLICT);

    let req_a = BorrowCopyInput {
        copy_code: "RACE-001".to_owned(),
        borrower_user_id: active_student,
        borrower_type: BorrowerType::Student,
        notes: None,
    };
    let req_b = req_a.clone();
    let (res_a, res_b) = tokio::join!(
        borrow_copy(
            &pool,
            students.as_ref(),
            employees.as_ref(),
            Jakarta,
            librarian,
            req_a
        ),
        borrow_copy(
            &pool,
            students.as_ref(),
            employees.as_ref(),
            Jakarta,
            librarian,
            req_b
        ),
    );
    let ok_count = usize::from(res_a.is_ok()) + usize::from(res_b.is_ok());
    let conflict_count = usize::from(
        res_a
            .as_ref()
            .is_err_and(|e| e.status_code() == axum::http::StatusCode::CONFLICT),
    ) + usize::from(
        res_b
            .as_ref()
            .is_err_and(|e| e.status_code() == axum::http::StatusCode::CONFLICT),
    );
    assert_eq!(ok_count, 1);
    assert_eq!(conflict_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn overdue_damaged_return_creates_two_fines_and_supports_pay_waive(
    pool: PgPool,
) -> TestResult {
    let _copy_id = seed_copy(&pool, "DMG-001").await?;
    let student = Uuid::new_v4();
    let librarian = Uuid::new_v4();
    let students = FakeStudents {
        statuses: HashMap::from([(student, "ACTIVE".to_owned())]),
    };
    let employees = FakeEmployees { valid: vec![] };

    let loan = borrow_copy(
        &pool,
        &students,
        &employees,
        Jakarta,
        librarian,
        BorrowCopyInput {
            copy_code: "DMG-001".to_owned(),
            borrower_user_id: student,
            borrower_type: BorrowerType::Student,
            notes: None,
        },
    )
    .await?;

    let overdue_due = today_jakarta(Jakarta) - Duration::days(3);
    sqlx::query("UPDATE book_loans SET due_date = $1 WHERE id = $2")
        .bind(overdue_due)
        .bind(loan.id)
        .execute(&pool)
        .await?;

    let ret = return_loan(
        &pool,
        Jakarta,
        loan.id,
        librarian,
        ReturnLoanInput {
            return_condition: ReturnCondition::Damaged,
            damage_fee_rupiah: Some(15_000),
            notes: Some("Sampul sobek".to_owned()),
        },
    )
    .await?;
    assert_eq!(ret.loan.status, LoanStatus::Returned);
    assert_eq!(ret.fines.len(), 2);
    assert!(
        ret.fines
            .iter()
            .any(|f| f.reason == FineReason::Overdue && f.amount_rupiah >= 1_000)
    );
    assert!(
        ret.fines
            .iter()
            .any(|f| f.reason == FineReason::DamagedBook && f.amount_rupiah == 15_000)
    );

    let copy = find_copy_by_code(&pool, "DMG-001").await?;
    assert_eq!(copy.status, CopyStatus::Maintenance);

    let paid = pay_fine(&pool, ret.fines[0].id, librarian).await?;
    assert_eq!(paid.status, FineStatus::Paid);
    assert!(pay_fine(&pool, ret.fines[0].id, librarian).await.is_err());

    assert!(
        waive_fine(
            &pool,
            ret.fines[1].id,
            librarian,
            WaiveFineInput {
                reason: "   ".to_owned()
            }
        )
        .await
        .is_err()
    );
    let waived = waive_fine(
        &pool,
        ret.fines[1].id,
        librarian,
        WaiveFineInput {
            reason: "Dispensasi wali kelas".to_owned(),
        },
    )
    .await?;
    assert_eq!(waived.status, FineStatus::Waived);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn renew_and_mark_lost_on_overdue_enforce_business_invariants(pool: PgPool) -> TestResult {
    let _c1 = seed_copy(&pool, "REN-001").await?;
    let _c2 = seed_copy(&pool, "LOST-001").await?;
    let student = Uuid::new_v4();
    let librarian = Uuid::new_v4();
    let students = FakeStudents {
        statuses: HashMap::from([(student, "ACTIVE".to_owned())]),
    };
    let employees = FakeEmployees { valid: vec![] };

    let l1 = borrow_copy(
        &pool,
        &students,
        &employees,
        Jakarta,
        librarian,
        BorrowCopyInput {
            copy_code: "REN-001".to_owned(),
            borrower_user_id: student,
            borrower_type: BorrowerType::Student,
            notes: None,
        },
    )
    .await?;
    let renewed = renew_loan(&pool, Jakarta, l1.id).await?;
    assert_eq!(renewed.renewal_count, 1);
    assert!(renewed.due_date > l1.due_date);
    assert!(renew_loan(&pool, Jakarta, l1.id).await.is_err());

    let returned_by_code = return_by_code(
        &pool,
        Jakarta,
        "REN-001",
        librarian,
        ReturnLoanInput {
            return_condition: ReturnCondition::Good,
            damage_fee_rupiah: None,
            notes: None,
        },
    )
    .await?;
    assert_eq!(returned_by_code.loan.status, LoanStatus::Returned);

    let l2 = borrow_copy(
        &pool,
        &students,
        &employees,
        Jakarta,
        librarian,
        BorrowCopyInput {
            copy_code: "LOST-001".to_owned(),
            borrower_user_id: student,
            borrower_type: BorrowerType::Student,
            notes: None,
        },
    )
    .await?;
    let lost_due = today_jakarta(Jakarta) - Duration::days(5);
    sqlx::query("UPDATE book_loans SET due_date = $1 WHERE id = $2")
        .bind(lost_due)
        .bind(l2.id)
        .execute(&pool)
        .await?;
    let lost = mark_loan_lost(
        &pool,
        Jakarta,
        l2.id,
        librarian,
        MarkLostInput {
            replacement_amount_rupiah: Some(45_000),
            notes: Some("Hilang di rumah".to_owned()),
        },
    )
    .await?;
    assert_eq!(lost.loan.status, LoanStatus::Lost);
    assert_eq!(lost.fines.len(), 1);
    assert_eq!(lost.fines[0].reason, FineReason::LostBook);
    assert_eq!(lost.fines[0].amount_rupiah, 45_000);
    let lost_copy = find_copy_by_code(&pool, "LOST-001").await?;
    assert_eq!(lost_copy.status, CopyStatus::Retired);
    assert_eq!(lost_copy.condition, CopyCondition::Lost);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn return_and_renew_work_on_single_connection_pool_without_deadlock(
    pool: PgPool,
) -> TestResult {
    let _c1 = seed_copy(&pool, "POOL-001").await?;
    let student = Uuid::new_v4();
    let librarian = Uuid::new_v4();
    let students = FakeStudents {
        statuses: HashMap::from([(student, "ACTIVE".to_owned())]),
    };
    let employees = FakeEmployees { valid: vec![] };
    let loan = borrow_copy(
        &pool,
        &students,
        &employees,
        Jakarta,
        librarian,
        BorrowCopyInput {
            copy_code: "POOL-001".to_owned(),
            borrower_user_id: student,
            borrower_type: BorrowerType::Student,
            notes: None,
        },
    )
    .await?;

    let tiny_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_with((*pool.connect_options()).clone())
        .await?;

    let renewed = renew_loan(&tiny_pool, Jakarta, loan.id).await?;
    assert_eq!(renewed.renewal_count, 1);
    let settled = return_loan(
        &tiny_pool,
        Jakarta,
        loan.id,
        librarian,
        ReturnLoanInput {
            return_condition: ReturnCondition::Good,
            damage_fee_rupiah: None,
            notes: None,
        },
    )
    .await?;
    assert_eq!(settled.loan.status, LoanStatus::Returned);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_borrow_of_different_copies_enforces_borrower_quota(pool: PgPool) -> TestResult {
    let _c1 = seed_copy(&pool, "QUOTA-001").await?;
    let _c2 = seed_copy(&pool, "QUOTA-002").await?;
    sqlx::query("UPDATE library_policies SET max_active_loans = 1 WHERE borrower_type = 'STUDENT'")
        .execute(&pool)
        .await?;

    let student = Uuid::new_v4();
    let librarian = Uuid::new_v4();
    let students = Arc::new(FakeStudents {
        statuses: HashMap::from([(student, "ACTIVE".to_owned())]),
    });
    let employees = Arc::new(FakeEmployees { valid: vec![] });

    let req_a = BorrowCopyInput {
        copy_code: "QUOTA-001".to_owned(),
        borrower_user_id: student,
        borrower_type: BorrowerType::Student,
        notes: None,
    };
    let req_b = BorrowCopyInput {
        copy_code: "QUOTA-002".to_owned(),
        borrower_user_id: student,
        borrower_type: BorrowerType::Student,
        notes: None,
    };
    let (res_a, res_b) = tokio::join!(
        borrow_copy(
            &pool,
            students.as_ref(),
            employees.as_ref(),
            Jakarta,
            librarian,
            req_a
        ),
        borrow_copy(
            &pool,
            students.as_ref(),
            employees.as_ref(),
            Jakarta,
            librarian,
            req_b
        ),
    );
    let ok_count = usize::from(res_a.is_ok()) + usize::from(res_b.is_ok());
    let conflict_count = usize::from(
        res_a
            .as_ref()
            .is_err_and(|e| e.status_code() == axum::http::StatusCode::CONFLICT),
    ) + usize::from(
        res_b
            .as_ref()
            .is_err_and(|e| e.status_code() == axum::http::StatusCode::CONFLICT),
    );
    assert_eq!(ok_count, 1);
    assert_eq!(conflict_count, 1);
    Ok(())
}
