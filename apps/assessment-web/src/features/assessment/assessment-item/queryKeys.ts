export const assessmentItemQueryKeys = {
  all: ['assessment', 'items'] as const,
  assignments: (semesterId: string | null) =>
    ['assessment', 'assignments', semesterId] as const,
  list: (assignmentIds: readonly string[]) =>
    [...assessmentItemQueryKeys.all, 'list', ...assignmentIds] as const,
  importTitles: (teachingAssignmentId: string) =>
    [
      ...assessmentItemQueryKeys.all,
      'import-titles',
      teachingAssignmentId,
    ] as const,
}
