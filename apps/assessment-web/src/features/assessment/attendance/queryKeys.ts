export const attendanceQueryKeys = {
  all: ['attendance'] as const,
  my: ['attendance', 'me'] as const,
  lookupsSemesters: ['attendance', 'lookups', 'semesters'] as const,
  classrooms: (semesterId: string) =>
    ['attendance', 'classrooms', semesterId] as const,
  studentCounts: (semesterId: string, classroomIds: string[]) =>
    ['attendance', 'student-counts', semesterId, classroomIds] as const,
  input: (classroomId: string, semesterId: string, date: string) =>
    ['attendance', 'input', classroomId, semesterId, date] as const,
  recap: (
    semesterId: string,
    classroomIds: string[],
    month: number,
    year: number,
  ) => ['attendance', 'recap', semesterId, classroomIds, month, year] as const,
  trend: (semesterId: string, classroomIds: string[]) =>
    ['attendance', 'trend', semesterId, classroomIds] as const,
}
