export const studentScoreQueryKeys = {
  all: ['student-scores'] as const,
  my: (params?: { semesterId?: string; enrollmentId?: string }) =>
    ['student-scores', 'me', params ?? {}] as const,
  roster: (assessmentItemId: string) =>
    ['student-scores', 'roster', assessmentItemId] as const,
}
