ALTER TABLE attendance_periods ADD COLUMN working_days INTEGER CHECK (working_days >= 0);
