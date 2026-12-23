use platform_core::error::AppError;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{AssignSeatInput, ExamRoomSeat, NewExamRoomSeat};
use crate::modules::exam_rooms::dtos::AssignSeatsRequest;
use crate::modules::exam_rooms::repo;
use crate::state::ExamState;

use super::RoomAccessService;

const MAX_MANUAL_SEATS: usize = 500;

pub(crate) async fn list_room_seats(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
) -> Result<Vec<ExamRoomSeat>, AppError> {
    RoomAccessService::new(&state.pool)
        .assert_can_view(user, room_id)
        .await?;
    repo::seats::list_seats_by_room(&state.pool, room_id).await
}

pub(crate) async fn assign_or_distribute_seats(
    state: &ExamState,
    room_id: Uuid,
    req: AssignSeatsRequest,
) -> Result<Vec<ExamRoomSeat>, AppError> {
    if req.students.len() > MAX_MANUAL_SEATS {
        return Err(AppError::bad_request("TOO_MANY_STUDENTS").with("max", MAX_MANUAL_SEATS));
    }
    let room = repo::rooms::find_room_by_id(&state.pool, room_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_ROOM_NOT_FOUND"))?;
    if let Some(room_ids) = req.room_ids.filter(|ids| !ids.is_empty()) {
        let students: Vec<NewExamRoomSeat> = req
            .students
            .into_iter()
            .map(|s| NewExamRoomSeat {
                student_id: s.student_id,
                classroom_id: s.classroom_id,
            })
            .collect();
        return repo::seat_distribute::auto_distribute_seats(
            &state.pool,
            room.event_id,
            &room_ids,
            &students,
            req.interleave_by_classroom.unwrap_or(false),
        )
        .await;
    }
    let mut inputs = Vec::with_capacity(req.students.len());
    for (idx, item) in req.students.into_iter().enumerate() {
        let default_num = i32::try_from(idx + 1).unwrap_or(i32::MAX);
        let seat_number = item.seat_number.unwrap_or(default_num);
        if seat_number < 1 {
            return Err(AppError::bad_request("FIELD_NOT_POSITIVE").with("field", "seatNumber"));
        }
        inputs.push(AssignSeatInput {
            room_id,
            event_id: room.event_id,
            student_id: item.student_id,
            classroom_id: item.classroom_id,
            seat_number,
        });
    }
    repo::seats::assign_seats_atomic(&state.pool, room.event_id, room_id, &inputs).await
}
