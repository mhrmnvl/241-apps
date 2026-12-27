INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM (VALUES
    ('ACADEMIC_ADMIN', 'library-clearance.read'),
    ('ADMISSION_ADMIN', 'academic-years.read'),
    ('CURRICULUM_STAFF', 'employees.read'),
    ('EXAM_ADMIN', 'classrooms.read'),
    ('EXAM_ADMIN', 'enrollments.read'),
    ('EXAM_ADMIN', 'semesters.read'),
    ('EXAM_ADMIN', 'students.read'),
    ('EXAM_ADMIN', 'subjects.read'),
    ('FINANCE_STAFF', 'academic-years.read'),
    ('FINANCE_STAFF', 'admission-waves.read'),
    ('HEAD_OF_ADMINISTRATION', 'academic-years.read'),
    ('HEAD_OF_ADMINISTRATION', 'admission-waves.read'),
    ('OPERATOR', 'library-clearance.read'),
    ('STUDENT_AFFAIRS_STAFF', 'academic-years.read'),
    ('TREASURER', 'academic-years.read'),
    ('VICE_PRINCIPAL_CURRICULUM', 'admission-document-types.read'),
    ('VICE_PRINCIPAL_CURRICULUM', 'admission-waves.read'),
    ('VICE_PRINCIPAL_CURRICULUM', 'employees.read'),
    ('VICE_PRINCIPAL_STUDENT_AFFAIRS', 'academic-years.read'),
    ('VICE_PRINCIPAL_STUDENT_AFFAIRS', 'library-clearance.read'),
    ('VICE_PRINCIPAL_STUDENT_AFFAIRS', 'semesters.read'),
    ('VICE_PRINCIPAL_STUDENT_AFFAIRS', 'subjects.read')
) AS missing (role_code, permission_code)
JOIN roles r ON r.code = missing.role_code
JOIN permissions p ON p.code = missing.permission_code
ON CONFLICT (role_id, permission_id) DO NOTHING;
