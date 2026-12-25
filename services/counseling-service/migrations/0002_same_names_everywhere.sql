ALTER TABLE counseling_attachments RENAME COLUMN uploaded_by_user_id TO uploaded_by_id;
ALTER TABLE counseling_cases RENAME COLUMN created_by_user_id TO created_by_id;
ALTER TABLE counseling_cases RENAME COLUMN updated_by_user_id TO updated_by_id;
ALTER TABLE counseling_letter_settings RENAME COLUMN updated_by_user_id TO updated_by_id;
ALTER TABLE counseling_letters RENAME COLUMN issued_by_user_id TO issued_by_id;
ALTER TABLE counseling_letters RENAME COLUMN voided_by_user_id TO voided_by_id;
ALTER TABLE counseling_letters RENAME COLUMN created_by_user_id TO created_by_id;
ALTER TABLE counseling_letters RENAME COLUMN updated_by_user_id TO updated_by_id;
ALTER TABLE student_activities RENAME COLUMN created_by_user_id TO created_by_id;
ALTER TABLE student_activities RENAME COLUMN updated_by_user_id TO updated_by_id;
ALTER TABLE student_gate_passes RENAME COLUMN approved_by_user_id TO approved_by_id;
ALTER TABLE student_incidents RENAME COLUMN reported_by_user_id TO reported_by_id;
ALTER TABLE student_incidents RENAME COLUMN recorded_by_user_id TO recorded_by_id;

ALTER TABLE counseling_letters DROP CONSTRAINT counseling_letters_status_check;
UPDATE counseling_letters SET status = 'VOIDED' WHERE status = 'VOID';
ALTER TABLE counseling_letters ADD CONSTRAINT counseling_letters_status_check
  CHECK (status IN ('DRAFT', 'ISSUED', 'SIGNED_ARCHIVED', 'VOIDED'));
