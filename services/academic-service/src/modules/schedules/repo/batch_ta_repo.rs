use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

#[derive(FromRow)]
pub(super) struct ActiveSemester {
    pub id: Uuid,
    pub academic_year_id: Uuid,
}

#[derive(FromRow)]
pub(super) struct AssignmentPair {
    pub id: Uuid,
    pub employee_id: Uuid,
}

pub(super) async fn resolve_active_semester_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<ActiveSemester, AppError> {
    let sem: Option<ActiveSemester> = sqlx::query_as(
        "SELECT s.id, s.academic_year_id
         FROM semesters s
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE s.is_active = true AND s.deleted_at IS NULL AND ay.deleted_at IS NULL
         LIMIT 1",
    )
    .fetch_optional(&mut **tx)
    .await?;
    sem.ok_or_else(|| AppError::bad_request("Tidak ada semester aktif"))
}

pub(super) async fn validate_classroom_and_slots_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    active_year_id: Uuid,
    slot_ids: &[Uuid],
) -> Result<(), AppError> {
    let cls_year: Option<Uuid> = sqlx::query_scalar(
        "SELECT c.academic_year_id
         FROM classrooms c
         JOIN grades g ON g.id = c.grade_id
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.id = $1
           AND c.deleted_at IS NULL AND g.deleted_at IS NULL AND ay.deleted_at IS NULL",
    )
    .bind(classroom_id)
    .fetch_optional(&mut **tx)
    .await?;
    let year = cls_year.ok_or_else(|| AppError::not_found("Kelas tidak ditemukan"))?;
    if year != active_year_id {
        return Err(AppError::bad_request(
            "Kelas tidak berada pada tahun ajaran semester aktif",
        ));
    }
    if slot_ids.is_empty() {
        return Ok(());
    }
    let found: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM time_slots ts
         JOIN time_slot_types tst ON tst.id = ts.type_id
         WHERE ts.id = ANY($1) AND ts.deleted_at IS NULL AND tst.deleted_at IS NULL",
    )
    .bind(slot_ids)
    .fetch_one(&mut **tx)
    .await?;
    if found != i64::try_from(slot_ids.len()).unwrap_or(i64::MAX) {
        return Err(AppError::bad_request("Jam pelajaran tidak ditemukan"));
    }
    Ok(())
}

async fn restore_or_insert_ta_tx(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Uuid, AppError> {
    let soft_ta: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4 AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(soft_id) = soft_ta {
        let id: Uuid = sqlx::query_scalar(
            "UPDATE teaching_assignments SET deleted_at = NULL, passing_score = NULL
             WHERE id = $1 RETURNING id",
        )
        .bind(soft_id)
        .fetch_one(&mut **tx)
        .await?;
        return Ok(id);
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(id)
}

pub(super) async fn resolve_or_create_ta_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<AssignmentPair, AppError> {
    let existing: Option<AssignmentPair> = sqlx::query_as(
        "SELECT ta.id, ta.employee_id
         FROM teaching_assignments ta
         JOIN subjects subj ON subj.id = ta.subject_id
         WHERE ta.classroom_id = $1 AND ta.subject_id = $2 AND ta.semester_id = $3
           AND ta.deleted_at IS NULL AND subj.deleted_at IS NULL
         ORDER BY ta.id ASC LIMIT 1",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(pair) = existing {
        return Ok(pair);
    }
    let live_subj: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subjects WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(subject_id)
    .fetch_one(&mut **tx)
    .await?;
    if !live_subj {
        return Err(AppError::bad_request("Mata pelajaran tidak ditemukan"));
    }
    let employee_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT employee_id FROM teaching_assignments
         WHERE subject_id = $1 AND deleted_at IS NULL
         ORDER BY (semester_id = $2) DESC, id ASC LIMIT 1",
    )
    .bind(subject_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    let employee_id = employee_id.ok_or_else(|| {
        AppError::bad_request(format!(
            "Belum ada guru pengampu untuk mata pelajaran {subject_id}"
        ))
    })?;
    let ta_id =
        restore_or_insert_ta_tx(tx, employee_id, classroom_id, subject_id, semester_id).await?;
    Ok(AssignmentPair {
        id: ta_id,
        employee_id,
    })
}
