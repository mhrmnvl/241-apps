use std::collections::{BTreeMap, HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::enrollments::domain::{ClassSeats, FullClass, Placement, capacity_lock_key};
use crate::modules::enrollments::repo::{self, placements, tx_queries};
use crate::state::StudentState;

#[derive(Debug, Default)]
pub(crate) struct PlaceOutcome {
    pub placed: Vec<Uuid>,
    pub already_enrolled: Vec<Uuid>,
}

pub(crate) async fn load_seats(
    state: &StudentState,
    classroom_ids: impl IntoIterator<Item = Uuid>,
) -> Result<HashMap<Uuid, ClassSeats>, AppError> {
    let wanted: HashSet<Uuid> = classroom_ids.into_iter().collect();
    let ids: Vec<Uuid> = wanted.iter().copied().collect();
    let seats: HashMap<Uuid, ClassSeats> = state
        .academic_lookup
        .list_classrooms_by_ids(&ids)
        .await?
        .into_iter()
        .map(|class| (class.id, class.into()))
        .collect();
    match wanted.iter().find(|id| !seats.contains_key(id)) {
        Some(id) => Err(AppError::not_found(format!(
            "Kelas dengan ID {id} tidak ditemukan"
        ))),
        None => Ok(seats),
    }
}

pub(crate) async fn lock_classes_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
) -> Result<(), AppError> {
    let mut keys: Vec<String> = rows
        .iter()
        .map(|row| capacity_lock_key(row.classroom_id, row.semester_id))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    repo::acquire_capacity_locks(tx, &keys).await
}

pub(crate) async fn find_full_classes_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
    seats: &HashMap<Uuid, ClassSeats>,
) -> Result<Vec<FullClass>, AppError> {
    let mut arriving: BTreeMap<(Uuid, Uuid), i64> = BTreeMap::new();
    for row in rows {
        *arriving
            .entry((row.classroom_id, row.semester_id))
            .or_default() += 1;
    }
    let mut full = Vec::new();
    for ((classroom_id, semester_id), incoming) in arriving {
        let class = seats
            .get(&classroom_id)
            .ok_or_else(|| AppError::internal("class capacity was not loaded"))?;
        let enrolled = tx_queries::count_active_in_tx(tx, classroom_id, semester_id).await?;
        let free = (i64::from(class.capacity) - enrolled).max(0);
        if incoming > free {
            full.push(FullClass {
                classroom_id,
                code: class.code.clone(),
                capacity: class.capacity,
                enrolled,
                incoming,
                missing: incoming - free,
            });
        }
    }
    Ok(full)
}

pub(crate) async fn check_seats_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
    seats: &HashMap<Uuid, ClassSeats>,
) -> Result<(), AppError> {
    let full = find_full_classes_in_tx(tx, rows, seats).await?;
    if full.is_empty() {
        return Ok(());
    }
    let details: Vec<String> = full
        .iter()
        .map(|class| {
            format!(
                "{}: kapasitas {}, terisi {}, kurang {} kursi",
                class.code, class.capacity, class.enrolled, class.missing
            )
        })
        .collect();
    Err(AppError::bad_request(format!(
        "Kapasitas kelas tidak cukup. {}",
        details.join("; ")
    )))
}

pub(crate) async fn place_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
    seats: Option<&HashMap<Uuid, ClassSeats>>,
) -> Result<PlaceOutcome, AppError> {
    lock_classes_in_tx(tx, rows).await?;
    let mut taken = placements::find_live(tx, rows).await?;
    let mut outcome = PlaceOutcome::default();
    let mut arriving = Vec::with_capacity(rows.len());
    for row in rows {
        if taken.insert((row.student_id, row.semester_id)) {
            arriving.push(*row);
        } else {
            outcome.already_enrolled.push(row.student_id);
        }
    }
    if let Some(seats) = seats {
        check_seats_in_tx(tx, &arriving, seats).await?;
    }
    let mut saved = placements::restore(tx, &arriving).await?;
    arriving.retain(|row| !saved.contains(&(row.student_id, row.semester_id)));
    let inserted = placements::insert(tx, &arriving).await?;
    for row in &arriving {
        if !inserted.contains(&(row.student_id, row.semester_id)) {
            outcome.already_enrolled.push(row.student_id);
        }
    }
    saved.extend(inserted);
    outcome.placed = saved
        .into_iter()
        .map(|(student_id, _)| student_id)
        .collect();
    Ok(outcome)
}
