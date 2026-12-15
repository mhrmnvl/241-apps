export const extracurricularQueryKeys = {
  all: ['extracurricular'] as const,
  semesters: ['extracurricular', 'semesters'] as const,
  list: (semesterId: string) =>
    ['extracurricular', 'list', semesterId] as const,
  scores: (id: string, semesterId: string) =>
    ['extracurricular', 'scores', id, semesterId] as const,
  members: (id: string, semesterId: string) =>
    ['extracurricular', 'members', id, semesterId] as const,
  enrollments: (semesterId: string) =>
    ['extracurricular', 'enrollments', semesterId] as const,
}
