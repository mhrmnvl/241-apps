export const cocurricularQueryKeys = {
  all: ['cocurricular'] as const,
  dimensions: ['cocurricular', 'dimensions'] as const,
  teacherCandidates: ['cocurricular', 'teacher-candidates'] as const,
  teachers: (classroomId: string, semesterId: string) =>
    ['cocurricular', 'teachers', classroomId, semesterId] as const,
  detail: (classroomId: string, semesterId: string) =>
    ['cocurricular', 'detail', classroomId, semesterId] as const,
}
