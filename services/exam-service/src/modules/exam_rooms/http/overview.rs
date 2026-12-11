use axum::extract::{Path, Query, RawQuery, State};
use jiff::Timestamp;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    RoomFieldNoteDto, RoomMonitorQuery, RoomMonitorResponseDto, RoomOverviewDto, RoomOverviewQuery,
    RoomReportListQuery, RoomReportSummaryDto,
};
use crate::modules::exam_rooms::use_cases;
use crate::state::ExamState;

const ROOM_VIEW_PERMS: &[&str] = &[
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
];

fn parse_slot_ids_query(raw: Option<&str>) -> Result<Option<Vec<Uuid>>, ExamError> {
    let Some(qs) = raw else {
        return Ok(None);
    };
    let mut values = Vec::new();
    let mut seen = false;
    for pair in qs.split('&').filter(|p| !p.is_empty()) {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        if k != "slotIds" {
            continue;
        }
        seen = true;
        let decoded = v.replace("%2C", ",").replace("%2c", ",");
        for item in decoded.split(',').filter(|s| !s.is_empty()) {
            let id = Uuid::parse_str(item)
                .map_err(|_| ExamError::bad_request("Parameter slotIds harus berupa UUID"))?;
            values.push(id);
        }
    }
    if !seen {
        return Ok(None);
    }
    if values.len() > 100 {
        return Err(ExamError::bad_request(
            "Maksimal 100 slotIds per permintaan",
        ));
    }
    Ok(Some(values))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/overview",
    tag = "Exam Rooms",
    summary = "Every active room, or only the rooms the caller staffs",
    params(RoomOverviewQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<RoomOverviewDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_rooms_overview(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<RoomOverviewQuery>,
) -> Result<ApiResponse<Vec<RoomOverviewDto>>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let rows =
        use_cases::overview::list_rooms_overview(&state, &user, query.event_id, Timestamp::now())
            .await?;
    Ok(ApiResponse::ok(rows))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/field-notes",
    tag = "Exam Rooms",
    summary = "Field notes of every room the caller may see, for each room's current slot or the given slots",
    params(
        ("slotIds" = Option<Vec<Uuid>>, Query, description = "Comma-separated supervisor slot ids. Omitted: the slot each room is on now.")
    ),
    responses(
        (status = 200, body = ApiResponse<Vec<RoomFieldNoteDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_field_notes(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    RawQuery(raw_query): RawQuery,
) -> Result<ApiResponse<Vec<RoomFieldNoteDto>>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let slot_ids = parse_slot_ids_query(raw_query.as_deref())?;
    let rows =
        use_cases::overview::list_field_notes(&state, &user, slot_ids, Timestamp::now()).await?;
    Ok(ApiResponse::ok(rows))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/reports",
    tag = "Exam Rooms",
    summary = "Every Berita Acara the caller may see, one row per supervisor slot",
    params(RoomReportListQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<RoomReportSummaryDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_room_reports(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<RoomReportListQuery>,
) -> Result<ApiResponse<Vec<RoomReportSummaryDto>>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let rows = use_cases::report_list::list_room_reports(&state, &user, query.event_id).await?;
    Ok(ApiResponse::ok(rows))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/monitor",
    tag = "Exam Rooms",
    summary = "The paginated real-time participant roster of this room",
    params(("roomId" = Uuid, Path), RoomMonitorQuery),
    responses(
        (status = 200, body = RoomMonitorResponseDto),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_room_monitor(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
    Query(query): Query<RoomMonitorQuery>,
) -> Result<RoomMonitorResponseDto, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    use_cases::monitor::get_room_monitor(&state, &user, room_id, query, Timestamp::now()).await
}
