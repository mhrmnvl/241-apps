ALTER TABLE exam_package_reviews RENAME COLUMN by_user_id TO actor_id;
ALTER TABLE exam_room_field_notes RENAME COLUMN recorded_by TO recorded_by_id;
ALTER TABLE exam_room_report_absences RENAME COLUMN recorded_by TO recorded_by_id;
ALTER TABLE exam_room_reports RENAME COLUMN submitted_by_user_id TO submitted_by_id;
ALTER TABLE exam_room_reports RENAME COLUMN verified_by_user_id TO verified_by_id;
