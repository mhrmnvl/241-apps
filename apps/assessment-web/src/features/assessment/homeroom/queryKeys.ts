export const homeroomKeys = {
  all: ['homeroom'] as const,
  classrooms: (semesterId: string) =>
    ['homeroom', 'classrooms', semesterId] as const,
  data: (classroomId: string, semesterId: string) =>
    ['homeroom', 'data', classroomId, semesterId] as const,
  legger: (classroomId: string, semesterId: string) =>
    ['homeroom', 'legger', classroomId, semesterId] as const,
  identity: (classroomId: string, semesterId: string) =>
    ['homeroom', 'identity', classroomId, semesterId] as const,
}
