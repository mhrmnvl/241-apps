import type { ExamAdjustmentScope, ExamScoreGroup } from './types'

export const examScoreQueryKeys = {
  all: ['exam-score'] as const,
  groups: (semesterId: string) => ['exam-score', 'groups', semesterId] as const,
  scores: (group: ExamScoreGroup | null) =>
    [
      'exam-score',
      'scores',
      group?.semesterId,
      group?.classroomId,
      group?.subjectId,
    ] as const,
  adjustments: (scope: ExamAdjustmentScope | null) =>
    ['exam-score', 'adjustments', scope] as const,
  classrooms: ['exam-score', 'lookups', 'classrooms'] as const,
  subjects: ['exam-score', 'lookups', 'subjects'] as const,
  roster: (classroomId: string, semesterId: string) =>
    ['exam-score', 'lookups', 'roster', classroomId, semesterId] as const,
}
