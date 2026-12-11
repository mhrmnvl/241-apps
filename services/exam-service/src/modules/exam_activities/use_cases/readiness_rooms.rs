use std::collections::HashSet;

use jiff::Timestamp;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{ReadinessCheck, ReadinessKey};
use crate::modules::exam_activities::repo;
use crate::modules::exam_activities::repo::readiness::{
    EventRoomRow, EventRoomsSnapshot, EventSupervisorRow,
};
use crate::modules::exam_packages::ExamPackageStatus;
use crate::state::ExamState;

pub(super) async fn package_check(
    state: &ExamState,
    package_id: Option<Uuid>,
) -> Result<ReadinessCheck, ExamError> {
    let status = match package_id {
        None => None,
        Some(pid) => repo::read::find_package_status(&state.pool, pid).await?,
    };
    let ok = matches!(
        status,
        Some(ExamPackageStatus::Approved | ExamPackageStatus::Locked)
    );
    let detail = if ok {
        "Paket soal siap"
    } else if status.is_none() {
        "Paket soal belum dipasang"
    } else {
        "Paket belum disetujui"
    };
    Ok(ReadinessCheck {
        key: ReadinessKey::Package,
        ok,
        detail: detail.to_owned(),
    })
}

pub(super) async fn schedules_check(
    state: &ExamState,
    activity_id: Uuid,
    grade_classrooms: &[Uuid],
) -> Result<ReadinessCheck, ExamError> {
    let scheduled: HashSet<Uuid> = repo::read::list_schedules(&state.pool, activity_id)
        .await?
        .into_iter()
        .map(|s| s.classroom_id)
        .collect();
    let unscheduled = grade_classrooms
        .iter()
        .filter(|id| !scheduled.contains(*id))
        .count();
    Ok(ReadinessCheck {
        key: ReadinessKey::Schedules,
        ok: unscheduled == 0,
        detail: if unscheduled == 0 {
            "Semua kelas sudah punya jadwal".to_owned()
        } else {
            format!("{unscheduled} kelas belum punya jadwal")
        },
    })
}

fn has_covering_supervisor(slots: &[EventSupervisorRow], starts_at: Timestamp) -> bool {
    slots.iter().any(|slot| {
        slot.starts_at.to_jiff() <= starts_at
            && starts_at < slot.ends_at.to_jiff()
            && slot.actual_user_id.or(slot.scheduled_user_id).is_some()
    })
}

fn format_room_names(rooms: &[&EventRoomRow]) -> String {
    rooms
        .iter()
        .map(|room| room.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

async fn number_check(
    state: &ExamState,
    student_ids: &[Uuid],
    semester_id: Uuid,
) -> ReadinessCheck {
    match state
        .student
        .lookup_participant_numbers(student_ids, semester_id)
        .await
    {
        Ok(found) => {
            let missing = student_ids
                .iter()
                .filter(|id| !found.contains_key(*id))
                .count();
            ReadinessCheck {
                key: ReadinessKey::Numbers,
                ok: missing == 0,
                detail: if missing == 0 {
                    "Semua siswa sudah punya nomor peserta".to_owned()
                } else {
                    format!("{missing} siswa belum punya nomor peserta")
                },
            }
        }
        Err(err) => {
            tracing::warn!(
                semester_id = %semester_id,
                error = %err,
                "Participant numbers unavailable for readiness"
            );
            ReadinessCheck {
                key: ReadinessKey::Numbers,
                ok: false,
                detail: "Nomor peserta tidak dapat dimuat".to_owned(),
            }
        }
    }
}

fn room_staffing_checks(
    used: &[&EventRoomRow],
    event: &EventRoomsSnapshot,
    starts_at: Timestamp,
) -> [ReadinessCheck; 2] {
    let unsupervised: Vec<&EventRoomRow> = used
        .iter()
        .copied()
        .filter(|room| {
            let slots = event
                .supervisors
                .get(&room.id)
                .map_or(&[][..], Vec::as_slice);
            !has_covering_supervisor(slots, starts_at)
        })
        .collect();
    let untended: Vec<&EventRoomRow> = used
        .iter()
        .copied()
        .filter(|room| room.technician_user_id.is_none())
        .collect();
    [
        ReadinessCheck {
            key: ReadinessKey::Supervisors,
            ok: unsupervised.is_empty(),
            detail: if unsupervised.is_empty() {
                "Semua ruang punya pengawas".to_owned()
            } else {
                format!("Ruang tanpa pengawas: {}", format_room_names(&unsupervised))
            },
        },
        ReadinessCheck {
            key: ReadinessKey::Technicians,
            ok: untended.is_empty(),
            detail: if untended.is_empty() {
                "Semua ruang punya teknisi".to_owned()
            } else {
                format!("Ruang tanpa teknisi: {}", format_room_names(&untended))
            },
        },
    ]
}

pub(super) async fn evaluate_room_checks(
    state: &ExamState,
    starts_at: Timestamp,
    semester_id: Uuid,
    classroom_set: &HashSet<Uuid>,
    students: &HashSet<Uuid>,
    event: &EventRoomsSnapshot,
) -> Vec<ReadinessCheck> {
    let seats: Vec<_> = event
        .seats
        .iter()
        .filter(|seat| classroom_set.contains(&seat.classroom))
        .collect();
    let seated: HashSet<Uuid> = seats.iter().map(|s| s.student).collect();
    let unseated = students.iter().filter(|id| !seated.contains(*id)).count();
    let used_ids: HashSet<Uuid> = seats.iter().map(|s| s.room).collect();
    let used: Vec<&EventRoomRow> = event
        .rooms
        .iter()
        .filter(|r| used_ids.contains(&r.id))
        .collect();
    let seated_vec: Vec<Uuid> = seated.into_iter().collect();
    let [supervisors_check, technicians_check] = room_staffing_checks(&used, event, starts_at);
    vec![
        ReadinessCheck {
            key: ReadinessKey::Seats,
            ok: unseated == 0,
            detail: if unseated == 0 {
                "Semua siswa sudah punya kursi".to_owned()
            } else {
                format!("{unseated} siswa belum punya kursi")
            },
        },
        number_check(state, &seated_vec, semester_id).await,
        supervisors_check,
        technicians_check,
    ]
}
