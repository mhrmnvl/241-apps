mod attendance_files;
mod event_bulk;
mod events;
mod openapi;
mod overview;
mod participant_numbers;
mod report_files;
mod reports;
mod room_ops;
mod rooms;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::state::ExamState;

pub use openapi::ExamRoomsApi;

pub fn events_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-events",
            get(events::handle_list_events).post(events::handle_create_event),
        )
        .route(
            "/exam-events/{id}",
            get(events::handle_get_event).patch(events::handle_update_event),
        )
        .route(
            "/exam-events/{id}/rooms",
            get(events::handle_list_event_rooms).post(events::handle_create_room),
        )
        .route(
            "/exam-events/{id}/attendance-files/{fileId}",
            get(attendance_files::handle_download_attendance_file),
        )
}

fn overview_and_report_routes() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-rooms/overview",
            get(overview::handle_list_rooms_overview),
        )
        .route(
            "/exam-rooms/field-notes",
            get(overview::handle_list_field_notes),
        )
        .route(
            "/exam-rooms/reports",
            get(overview::handle_list_room_reports),
        )
        .route(
            "/exam-rooms/{roomId}/monitor",
            get(overview::handle_room_monitor),
        )
        .route(
            "/exam-rooms/{roomId}/reports/{slotId}",
            get(reports::handle_get_room_report).put(reports::handle_save_room_report),
        )
        .route(
            "/exam-rooms/{roomId}/reports/{slotId}/absences",
            post(reports::handle_record_room_absence),
        )
        .route(
            "/exam-rooms/{roomId}/reports/{slotId}/field-notes",
            post(reports::handle_record_room_field_note),
        )
        .route(
            "/exam-rooms/{roomId}/reports/{slotId}/verify",
            post(reports::handle_verify_room_report),
        )
}

pub fn rooms_router() -> Router<ExamState> {
    overview_and_report_routes()
        .route("/exam-rooms/{roomId}", patch(rooms::handle_update_room))
        .route(
            "/exam-rooms/{roomId}/access-code",
            get(rooms::handle_get_access_code),
        )
        .route(
            "/exam-rooms/{roomId}/rotate-token",
            post(rooms::handle_rotate_token),
        )
        .route(
            "/exam-rooms/{roomId}/audit-logs",
            get(rooms::handle_list_audit_logs),
        )
        .route(
            "/exam-rooms/{roomId}/seats",
            get(rooms::handle_list_seats).post(rooms::handle_assign_seats),
        )
        .route(
            "/exam-rooms/{roomId}/seats/{studentId}/allow-late",
            post(room_ops::handle_allow_late_entry),
        )
        .route(
            "/exam-rooms/{roomId}/supervisors",
            get(room_ops::handle_list_supervisors).post(room_ops::handle_assign_supervisor),
        )
        .route(
            "/exam-rooms/{roomId}/supervisors/{slotId}/substitute",
            post(room_ops::handle_substitute_supervisor),
        )
        .route(
            "/exam-rooms/{roomId}/extend-time",
            post(room_ops::handle_extend_room_time),
        )
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-events/{id}/print-pack",
            get(event_bulk::handle_get_print_pack),
        )
        .route(
            "/exam-events/{id}/credentials/reset",
            post(event_bulk::handle_reset_credentials),
        )
        .route(
            "/exam-events/{id}/seats/generate",
            post(event_bulk::handle_generate_seats),
        )
        .route(
            "/exam-events/{id}/supervisor-slots/generate",
            post(event_bulk::handle_generate_supervisor_slots),
        )
        .route(
            "/exam-participant-numbers/issue",
            post(participant_numbers::handle_issue_participant_numbers),
        )
}

pub fn participant_numbers_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-participant-numbers/lookup",
        post(participant_numbers::handle_lookup_participant_numbers),
    )
}

pub fn upload_10mb_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-rooms/{roomId}/reports/{slotId}/submit",
            post(report_files::handle_submit_room_report),
        )
        .route(
            "/exam-rooms/{roomId}/reports/{slotId}/file",
            get(report_files::handle_download_room_report_file)
                .put(report_files::handle_replace_room_report_file),
        )
        .route(
            "/exam-events/{id}/attendance-files",
            get(attendance_files::handle_list_attendance_files)
                .put(attendance_files::handle_upload_attendance_file),
        )
}
