export const raporKeys = {
  all: ['rapor'] as const,
  list: (classroomId: string, semesterId: string) =>
    ['rapor', 'list', classroomId, semesterId] as const,
  mine: () => ['rapor', 'mine'] as const,
  myLearningSummary: () => ['rapor', 'my-learning-summary'] as const,
  detail: (id: string, scope: 'own' | 'any') =>
    ['rapor', 'detail', scope, id] as const,
  scores: (enrollmentId: string, scope: 'own' | 'any') =>
    ['rapor', 'scores', scope, enrollmentId] as const,
  printStudents: (classroomId: string, semesterId: string) =>
    ['rapor', 'print-students', classroomId, semesterId] as const,
}
