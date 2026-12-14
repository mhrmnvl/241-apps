import type { ExamAdjustmentScope } from './types'

export const examScoreQueryKeys = {
  all: ['exam-score'] as const,
  scores: (semesterId: string) => ['exam-score', 'scores', semesterId] as const,
  adjustments: (scope: ExamAdjustmentScope | null) =>
    ['exam-score', 'adjustments', scope] as const,
  classrooms: ['exam-score', 'lookups', 'classrooms'] as const,
  subjects: ['exam-score', 'lookups', 'subjects'] as const,
  roster: (classroomId: string, semesterId: string) =>
    ['exam-score', 'lookups', 'roster', classroomId, semesterId] as const,
}
