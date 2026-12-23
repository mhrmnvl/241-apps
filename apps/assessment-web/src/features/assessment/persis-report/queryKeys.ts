export const persisReportKeys = {
  classrooms: () => ['persis-report', 'classrooms'] as const,
  setting: () => ['persis-report', 'setting'] as const,
  status: (classroomId: string) =>
    ['persis-report', 'status', classroomId] as const,
}
