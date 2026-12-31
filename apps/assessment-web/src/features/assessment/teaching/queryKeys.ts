export const teachingQueryKeys = {
  all: ['assessment', 'teaching'] as const,
  mine: (semesterId: string | null) =>
    [...teachingQueryKeys.all, 'mine', semesterId] as const,
  directory: (semesterId: string | null) =>
    [...teachingQueryKeys.all, 'directory', semesterId] as const,
  empty: (semesterId: string | null) =>
    [...teachingQueryKeys.all, 'empty', semesterId] as const,
  items: (teachingAssignmentId: string) =>
    [...teachingQueryKeys.all, 'items', teachingAssignmentId] as const,
  weights: (teachingAssignmentId: string) =>
    [...teachingQueryKeys.all, 'weights', teachingAssignmentId] as const,
  finalScore: (classroomId: string, subjectId: string, semesterId: string) =>
    [
      ...teachingQueryKeys.all,
      'final-score',
      classroomId,
      subjectId,
      semesterId,
    ] as const,
}
