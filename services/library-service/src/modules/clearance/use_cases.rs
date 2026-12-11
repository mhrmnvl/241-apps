use std::collections::HashMap;

use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::clearance::domain::{
    BorrowerClearance, ClassroomClearanceReport, ClassroomStudentClearance, ClearanceStatus,
    evaluate_clearance,
};
use crate::modules::clearance::repo;
use crate::platform::academic_lookup::AcademicLookupPort;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::student_lookup::{ClassroomStudentRef, StudentLookupPort};

const MAX_BATCH_USERS: usize = 500;

pub(super) async fn check_borrower(
    pool: &PgPool,
    tz: &TimeZone,
    borrower_user_id: Uuid,
) -> Result<BorrowerClearance, AppError> {
    let mut map = repo::check_many(pool, &[borrower_user_id], today_jakarta(tz)).await?;
    Ok(map
        .remove(&borrower_user_id)
        .unwrap_or_else(|| evaluate_clearance(borrower_user_id, 0, 0, 0, 0)))
}

pub(super) async fn check_batch(
    pool: &PgPool,
    tz: &TimeZone,
    user_ids: &[Uuid],
) -> Result<Vec<BorrowerClearance>, AppError> {
    if user_ids.len() > MAX_BATCH_USERS {
        return Err(AppError::bad_request(
            "Maksimal 500 pengguna per permintaan cek bebas pustaka",
        ));
    }
    let map = repo::check_many(pool, user_ids, today_jakarta(tz)).await?;
    Ok(user_ids
        .iter()
        .map(|uid| {
            map.get(uid)
                .cloned()
                .unwrap_or_else(|| evaluate_clearance(*uid, 0, 0, 0, 0))
        })
        .collect())
}

fn build_classroom_rows(
    enrolled: Vec<ClassroomStudentRef>,
    clearance_map: &HashMap<Uuid, BorrowerClearance>,
    names: &HashMap<Uuid, String>,
) -> (Vec<ClassroomStudentClearance>, usize, usize) {
    let mut rows = Vec::with_capacity(enrolled.len());
    let mut clear_count = 0usize;
    let mut blocked_count = 0usize;
    for student in enrolled {
        let entry = clearance_map
            .get(&student.user_id)
            .cloned()
            .unwrap_or_else(|| evaluate_clearance(student.user_id, 0, 0, 0, 0));
        if entry.status == ClearanceStatus::Clear {
            clear_count += 1;
        } else {
            blocked_count += 1;
        }
        rows.push(ClassroomStudentClearance {
            student_id: student.student_id,
            user_id: student.user_id,
            nis: student.nis,
            name: student
                .name
                .or_else(|| names.get(&student.user_id).cloned()),
            status: entry.status,
            active_loan_count: entry.active_loan_count,
            overdue_loan_count: entry.overdue_loan_count,
            unpaid_fine_count: entry.unpaid_fine_count,
            unpaid_fine_total_rupiah: entry.unpaid_fine_total_rupiah,
        });
    }
    (rows, clear_count, blocked_count)
}

pub(super) async fn check_classroom(
    pool: &PgPool,
    tz: &TimeZone,
    academic: &dyn AcademicLookupPort,
    students: &dyn StudentLookupPort,
    profiles: &dyn ProfileLookupPort,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<ClassroomClearanceReport, AppError> {
    let resolved_semester = match semester_id {
        Some(id) => id,
        None => academic.active_semester_id().await?.ok_or_else(|| {
            AppError::bad_request("Tidak ada semester aktif untuk cek bebas pustaka kelas")
        })?,
    };
    let enrolled = students
        .list_active_by_classroom(classroom_id, resolved_semester)
        .await?;
    let user_ids: Vec<Uuid> = enrolled.iter().map(|s| s.user_id).collect();
    let clearance_map = repo::check_many(pool, &user_ids, today_jakarta(tz)).await?;
    let missing_names: Vec<Uuid> = enrolled
        .iter()
        .filter(|s| s.name.is_none())
        .map(|s| s.user_id)
        .collect();
    let names = profiles.resolve_names(&missing_names).await?;
    let (rows, clear_count, blocked_count) = build_classroom_rows(enrolled, &clearance_map, &names);
    Ok(ClassroomClearanceReport {
        classroom_id,
        semester_id: resolved_semester,
        total_students: rows.len(),
        clear_count,
        blocked_count,
        students: rows,
    })
}
