export const queryKeys = {
  academicCalendarTypes: ['academic', 'academic-calendar-types'] as const,
  academicYearsAll: ['academic', 'academic-years', 'all'] as const,
  classroomEnrollments: <A>(classroomId: A) =>
    ['academic', 'classroom-enrollments', classroomId] as const,
  classroomStructures: <A>(classroomId: A) =>
    ['academic', 'classroom-structures', classroomId] as const,
  classroomSupervisors: <A>(classroomId: A) =>
    ['academic', 'classroom-supervisors', classroomId] as const,
  classroomsActiveAll: ['academic', 'classrooms', 'active', 'all'] as const,
  classroomsAll: ['academic', 'classrooms', 'all'] as const,
  competitionFieldsAll: ['academic', 'competition-fields', 'all'] as const,
  competitionLevelsAll: ['academic', 'competition-levels', 'all'] as const,
  gradesActive: ['academic', 'grades', 'active'] as const,
  employeeEmployeesActive: ['employee', 'employees', 'active'] as const,
  infoCalendars: ['academic', 'info', 'calendars'] as const,
  infoMySchedules: ['academic', 'info', 'my-schedules'] as const,
  infoTimeSlots: ['academic', 'info', 'time-slots'] as const,
  lessonClassrooms: ['academic', 'lesson', 'classrooms'] as const,
  libraryClearance: <A>(classroomId: A) =>
    ['library', 'classroom-clearance', classroomId] as const,
  myClassroom: ['academic', 'my-classroom'] as const,
  parentsAll: ['academic', 'parents', 'all'] as const,
  promotionClassrooms: ['academic', 'promotion-classrooms'] as const,
  promotionRecommendations: ['academic', 'promotion-recommendations'] as const,
  referenceList: <A>(path: A) => ['academic', 'reference-list', path] as const,
  rosterEmployeesAll: ['academic', 'roster', 'employees', 'all'] as const,
  rosterStudentsAll: ['academic', 'roster', 'students', 'all'] as const,
  semesterTypes: ['academic', 'semester-types'] as const,
  semesters: ['academic', 'semesters'] as const,
  semestersAll: ['academic', 'semesters', 'all'] as const,
  students: ['academic', 'students'] as const,
  subjectsAll: ['academic', 'subjects', 'all'] as const,
  teachingAssignmentsAssignableSubjects: [
    'academic',
    'teaching-assignments',
    'assignable-subjects',
  ] as const,
}
