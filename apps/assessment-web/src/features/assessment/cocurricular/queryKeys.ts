export const cocurricularQueryKeys = {
  all: ['cocurricular'] as const,
  dimensions: ['cocurricular', 'dimensions'] as const,
  detail: (classroomId: string, semesterId: string) =>
    ['cocurricular', 'detail', classroomId, semesterId] as const,
}
