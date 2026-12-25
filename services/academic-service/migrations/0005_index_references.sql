CREATE INDEX classroom_structures_semester_id_idx ON classroom_structures (semester_id);
CREATE INDEX classroom_supervisors_semester_id_idx ON classroom_supervisors (semester_id);
CREATE INDEX grade_subject_layouts_subject_id_idx ON grade_subject_layouts (subject_id);
CREATE INDEX semesters_type_id_idx ON semesters (type_id);
CREATE INDEX student_achievements_field_id_idx ON student_achievements (field_id);
CREATE INDEX student_achievements_level_id_idx ON student_achievements (level_id);
