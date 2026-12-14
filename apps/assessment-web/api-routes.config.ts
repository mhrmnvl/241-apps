export const SERVICE_PREFIXES = {
  identity: [
    '/auth',
    '/sso',
    '/users',
    '/profiles',
    '/roles',
    '/permissions',
    '/school-units',
    '/religions',
    '/blood-types',
    '/regions',
  ],

  assessment: [
    '/assessment-items',
    '/assessment-settings',
    '/assessment-weights',
    '/attendances',
    '/cocurricular-scores',
    '/dashboards',
    '/exam-item-imports',
    '/exam-scores',
    '/extracurricular-scores',
    '/final-scores',
    '/homeroom',
    '/report-card-formats',
    '/student-report-cards',
    '/student-scores',
  ],

  academic: [
    '/academic-years',
    '/classrooms',
    '/extracurriculars',
    '/grades',
    '/semesters',
    '/subjects',
    '/teaching-assignments',
  ],

  student: ['/students', '/student-enrollments'],
} as const satisfies Record<string, readonly string[]>

export type RoutedService = keyof typeof SERVICE_PREFIXES

export const UNROUTED_PREFIXES: readonly string[] = []

export const HEALTH_ROUTES = [
  { path: '/health/identity', service: 'identity' },
  { path: '/health/assessment', service: 'assessment' },
  { path: '/health/academic', service: 'academic' },
  { path: '/health/student', service: 'student' },
] as const
