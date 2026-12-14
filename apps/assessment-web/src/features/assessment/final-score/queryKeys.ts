export const finalScoreKeys = {
  all: ['final-score'] as const,
  classrooms: (semesterId: string) =>
    ['final-score', 'classrooms', semesterId] as const,
  classroom: (classroomId: string, semesterId: string) =>
    ['final-score', 'classroom', classroomId, semesterId] as const,
}
