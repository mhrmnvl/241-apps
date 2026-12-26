export const reportCardKeys = {
  all: ['report-card'] as const,
  list: (classroomId: string, semesterId: string) =>
    ['report-card', 'list', classroomId, semesterId] as const,
  mine: () => ['report-card', 'mine'] as const,
  myLearningSummary: () => ['report-card', 'my-learning-summary'] as const,
  detail: (id: string, scope: 'own' | 'any') =>
    ['report-card', 'detail', scope, id] as const,
  scores: (enrollmentId: string, scope: 'own' | 'any') =>
    ['report-card', 'scores', scope, enrollmentId] as const,
  printStudents: (classroomId: string, semesterId: string) =>
    ['report-card', 'print-students', classroomId, semesterId] as const,
}
