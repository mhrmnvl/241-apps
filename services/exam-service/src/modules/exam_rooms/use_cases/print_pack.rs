use std::collections::{HashMap, HashSet};

use platform_core::error::{AppError, Refusal};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSeat, ExamRoomSupervisor};
use crate::modules::exam_rooms::dtos::{
    PrintPackDto, PrintPackEventDto, PrintPackRoomDto, PrintPackStudentDto, PrintPackSupervisorDto,
    PrintPackTechnicianDto,
};
use crate::modules::exam_rooms::repo;
use crate::state::ExamState;

use super::directory::{
    StudentDirectoryEntry, resolve_staff_names_best_effort, resolve_student_directory,
};

struct PackLookups {
    students: HashMap<Uuid, StudentDirectoryEntry>,
    classrooms: HashMap<Uuid, Option<String>>,
    numbers: HashMap<Uuid, String>,
    staff_names: HashMap<Uuid, String>,
}

struct RoomRelations {
    seats_by_room: HashMap<Uuid, Vec<ExamRoomSeat>>,
    supervisors_by_room: HashMap<Uuid, Vec<ExamRoomSupervisor>>,
    student_ids: Vec<Uuid>,
    classroom_ids: Vec<Uuid>,
    staff_ids: Vec<Uuid>,
}

fn build_pack_room(
    room: ExamRoom,
    mut room_seats: Vec<ExamRoomSeat>,
    slots: &[ExamRoomSupervisor],
    lookups: &PackLookups,
    missing: &mut usize,
) -> PrintPackRoomDto {
    room_seats.sort_by_key(|s| s.seat_number);
    let students = room_seats
        .into_iter()
        .map(|seat| {
            let meta = lookups.students.get(&seat.student_id);
            let participant_number = lookups.numbers.get(&seat.student_id).cloned();
            if participant_number.is_none() {
                *missing += 1;
            }
            PrintPackStudentDto {
                seat_number: seat.seat_number,
                student_id: seat.student_id,
                name: meta.and_then(|m| m.name.clone()),
                nis: meta.map(|m| m.nis.clone()),
                classroom_name: lookups
                    .classrooms
                    .get(&seat.classroom_id)
                    .cloned()
                    .flatten(),
                participant_number,
            }
        })
        .collect();
    let supervisors = slots
        .iter()
        .map(|slot| PrintPackSupervisorDto {
            starts_at: slot.starts_at,
            ends_at: slot.ends_at,
            name: slot
                .actual_user_id
                .and_then(|uid| lookups.staff_names.get(&uid).cloned()),
        })
        .collect();
    let technician = room.technician_user_id.map(|uid| PrintPackTechnicianDto {
        name: lookups.staff_names.get(&uid).cloned(),
    });
    PrintPackRoomDto {
        id: room.id,
        code: room.code,
        name: room.name,
        building: room.building,
        technician,
        supervisors,
        students,
    }
}

async fn load_room_relations(
    state: &ExamState,
    event_id: Uuid,
    rooms: &[ExamRoom],
) -> Result<RoomRelations, AppError> {
    let room_ids: Vec<Uuid> = rooms.iter().map(|r| r.id).collect();
    let room_set: HashSet<Uuid> = room_ids.iter().copied().collect();
    let (all_seats, all_slots) = tokio::try_join!(
        repo::seats::list_seats_by_event(&state.pool, event_id),
        repo::supervisors::list_supervisors_for_rooms(&state.pool, &room_ids),
    )?;
    let mut seats_by_room: HashMap<Uuid, Vec<ExamRoomSeat>> = HashMap::new();
    let (mut student_ids, mut classroom_ids) = (Vec::new(), Vec::new());
    for seat in all_seats {
        if room_set.contains(&seat.room_id) {
            student_ids.push(seat.student_id);
            classroom_ids.push(seat.classroom_id);
            seats_by_room.entry(seat.room_id).or_default().push(seat);
        }
    }
    let mut supervisors_by_room: HashMap<Uuid, Vec<ExamRoomSupervisor>> = HashMap::new();
    let mut staff_set: HashSet<Uuid> = rooms.iter().filter_map(|r| r.technician_user_id).collect();
    for slot in all_slots {
        if let Some(uid) = slot.actual_user_id {
            staff_set.insert(uid);
        }
        supervisors_by_room
            .entry(slot.room_id)
            .or_default()
            .push(slot);
    }
    Ok(RoomRelations {
        seats_by_room,
        supervisors_by_room,
        student_ids,
        classroom_ids,
        staff_ids: staff_set.into_iter().collect(),
    })
}

async fn load_pack_lookups(
    state: &ExamState,
    semester_id: Uuid,
    rel: &RoomRelations,
) -> Result<PackLookups, AppError> {
    let (students, classrooms, numbers) = if rel.student_ids.is_empty() {
        (HashMap::new(), HashMap::new(), HashMap::new())
    } else {
        let (st_map, class_rows, num_map) = tokio::try_join!(
            resolve_student_directory(state, &rel.student_ids),
            async {
                state
                    .academic
                    .classrooms_by_ids(&rel.classroom_ids)
                    .await
                    .map_err(AppError::from)
            },
            async {
                state
                    .student
                    .lookup_participant_numbers(&rel.student_ids, semester_id)
                    .await
                    .map_err(AppError::from)
            }
        )?;
        let cls_map = class_rows.into_iter().map(|c| (c.id, c.name)).collect();
        (st_map, cls_map, num_map)
    };
    let staff_names = resolve_staff_names_best_effort(state, &rel.staff_ids).await;
    Ok(PackLookups {
        students,
        classrooms,
        numbers,
        staff_names,
    })
}

pub(crate) async fn get_print_pack(
    state: &ExamState,
    event_id: Uuid,
    room_id: Option<Uuid>,
) -> Result<PrintPackDto, AppError> {
    let event = repo::events::find_event_by_id(&state.pool, event_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_EVENT_NOT_FOUND"))?;
    let mut rooms = repo::rooms::list_rooms_by_event(&state.pool, event_id).await?;
    if let Some(target) = room_id {
        rooms.retain(|r| r.id == target);
        if rooms.is_empty() {
            return Err(AppError::not_found("EXAM_ROOM_NOT_FOUND"));
        }
    }
    let mut rel = load_room_relations(state, event_id, &rooms).await?;
    let lookups = load_pack_lookups(state, event.semester_id, &rel).await?;
    let mut missing = 0_usize;
    let pack_rooms = rooms
        .into_iter()
        .map(|room| {
            let rid = room.id;
            let room_seats = rel.seats_by_room.remove(&rid).unwrap_or_default();
            let slots = rel
                .supervisors_by_room
                .get(&rid)
                .map_or(&[][..], Vec::as_slice);
            build_pack_room(room, room_seats, slots, &lookups, &mut missing)
        })
        .collect();
    let warnings = if missing > 0 {
        vec![Refusal::new("STUDENTS_WITHOUT_NUMBER").with("count", missing)]
    } else {
        Vec::new()
    };
    Ok(PrintPackDto {
        event: PrintPackEventDto {
            id: event.id,
            name: event.name,
            starts_at: event.starts_at,
            ends_at: event.ends_at,
        },
        rooms: pack_rooms,
        warnings,
    })
}
