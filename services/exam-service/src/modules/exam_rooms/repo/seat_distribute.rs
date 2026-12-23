use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{
    AssignSeatInput, ExamRoomSeat, NewExamRoomSeat, interleave_by_classroom,
};

use super::acquire_xact_lock;
use super::seats::insert_seat_tx;

async fn load_taken_by_room(
    conn: &mut PgConnection,
    room_ids: &[Uuid],
) -> Result<HashMap<Uuid, HashSet<i32>>, AppError> {
    let rows: Vec<(Uuid, i32)> =
        sqlx::query_as("SELECT room_id, seat_number FROM exam_room_seats WHERE room_id = ANY($1)")
            .bind(room_ids)
            .fetch_all(conn)
            .await?;
    let mut map: HashMap<Uuid, HashSet<i32>> = HashMap::new();
    for (rid, num) in rows {
        map.entry(rid).or_default().insert(num);
    }
    Ok(map)
}

fn next_free_seat(taken: &mut HashSet<i32>) -> i32 {
    let mut num = 1_i32;
    while taken.contains(&num) {
        num += 1;
    }
    taken.insert(num);
    num
}

pub(crate) async fn auto_distribute_seats(
    pool: &PgPool,
    event_id: Uuid,
    room_ids: &[Uuid],
    students: &[NewExamRoomSeat],
    interleave: bool,
) -> Result<Vec<ExamRoomSeat>, AppError> {
    let ordered = if interleave {
        interleave_by_classroom(students)
    } else {
        students.to_vec()
    };
    let mut tx = pool.begin().await?;
    acquire_xact_lock(&mut tx, &format!("exam:event:seats:{event_id}")).await?;
    let rooms: Vec<(Uuid, i32)> = sqlx::query_as(
        "SELECT id, capacity FROM exam_rooms
         WHERE id = ANY($1) AND event_id = $2
         ORDER BY code ASC, id ASC",
    )
    .bind(room_ids)
    .bind(event_id)
    .fetch_all(&mut *tx)
    .await?;
    let picked_ids: Vec<Uuid> = rooms.iter().map(|(id, _)| *id).collect();
    let mut used = load_taken_by_room(&mut tx, &picked_ids).await?;
    let mut seated: HashSet<Uuid> =
        sqlx::query_scalar("SELECT student_id FROM exam_room_seats WHERE event_id = $1")
            .bind(event_id)
            .fetch_all(&mut *tx)
            .await?
            .into_iter()
            .collect();
    let mut assigned = Vec::new();
    for student in ordered {
        if !seated.insert(student.student_id) {
            continue;
        }
        let Some(&(target_room, _)) = rooms.iter().find(|(rid, cap)| {
            used.get(rid).map_or(0, HashSet::len) < usize::try_from(*cap).unwrap_or(0)
        }) else {
            continue;
        };
        let seat_number = next_free_seat(used.entry(target_room).or_default());
        let input = AssignSeatInput {
            room_id: target_room,
            event_id,
            student_id: student.student_id,
            classroom_id: student.classroom_id,
            seat_number,
        };
        assigned.push(insert_seat_tx(&mut tx, &input).await?);
    }
    tx.commit().await?;
    Ok(assigned)
}
