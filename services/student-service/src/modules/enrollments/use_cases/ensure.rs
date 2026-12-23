use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::enrollments::domain::{ClassSeats, Placement};
pub(crate) use crate::modules::enrollments::repo::commands::duplicate_enrollment;
use crate::modules::enrollments::repo::{commands, tx_queries};
use crate::modules::enrollments::use_cases::place::{
    check_seats_in_tx, load_seats, lock_classes_in_tx, place_in_tx,
};
use crate::modules::enrollments::use_cases::transfer::require_active;
use crate::state::StudentState;

pub(crate) struct ClassTarget {
    classroom_id: Uuid,
    semester_id: Uuid,
    seats: HashMap<Uuid, ClassSeats>,
}

impl ClassTarget {
    fn placement(&self, student_id: Uuid) -> Placement {
        Placement {
            student_id,
            classroom_id: self.classroom_id,
            semester_id: self.semester_id,
        }
    }
}

pub(crate) async fn resolve(
    state: &StudentState,
    classroom_id: Option<Uuid>,
) -> Result<Option<ClassTarget>, AppError> {
    let Some(classroom_id) = classroom_id else {
        return Ok(None);
    };
    let semester = state
        .academic_lookup
        .find_active_semester()
        .await?
        .ok_or_else(|| {
            AppError::conflict(
                "NO_ACTIVE_SEMESTER",
                "Tidak ada semester aktif untuk pendaftaran kelas",
            )
        })?;
    Ok(Some(ClassTarget {
        classroom_id,
        semester_id: semester.id,
        seats: load_seats(state, [classroom_id]).await?,
    }))
}

pub(crate) async fn ensure_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    target: &ClassTarget,
    student_id: Uuid,
) -> Result<(), AppError> {
    let rows = [target.placement(student_id)];
    lock_classes_in_tx(tx, &rows).await?;
    let live = tx_queries::find_live_for_update(tx, student_id, target.semester_id).await?;
    let Some(current) = live else {
        let outcome = place_in_tx(tx, &rows, Some(&target.seats)).await?;
        return if outcome.already_enrolled.is_empty() {
            Ok(())
        } else {
            Err(duplicate_enrollment())
        };
    };
    if current.classroom_id == target.classroom_id {
        return Ok(());
    }
    require_active(&current.status)?;
    check_seats_in_tx(tx, &rows, &target.seats).await?;
    commands::transfer_in_tx(tx, current.id, target.classroom_id, None).await
}

pub(crate) async fn precheck(
    pool: &PgPool,
    target: &ClassTarget,
    student_id: Option<Uuid>,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    if let Some(student_id) = student_id {
        ensure_in_tx(&mut tx, target, student_id).await?;
    } else {
        let rows = [target.placement(Uuid::nil())];
        check_seats_in_tx(&mut tx, &rows, &target.seats).await?;
    }
    tx.rollback().await?;
    Ok(())
}
