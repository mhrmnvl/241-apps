export const assessmentWeightQueryKeys = {
  all: ['assessment', 'weights'] as const,
  byAssignment: (teachingAssignmentId: string) =>
    [...assessmentWeightQueryKeys.all, teachingAssignmentId] as const,
}
