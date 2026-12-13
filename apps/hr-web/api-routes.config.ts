export const SERVICE_PREFIXES = {
  identity: [
    '/auth',
    '/sso',
    '/profiles',
    '/school-units',
    '/religions',
    '/blood-types',
    '/regions',
  ],
  presence: ['/presence'],
  academic: [
    '/academic-years',
    '/academic-calendar-types',
    '/academic-calendars',
  ],
  hr: [
    '/employees',
    '/employee-positions',
    '/positions',
    '/position-categories',
    '/employment-types',
    '/payroll',
  ],
  student: ['/students'],
} as const satisfies Record<string, readonly string[]>

export type RoutedService = keyof typeof SERVICE_PREFIXES

export const UNROUTED_PREFIXES: readonly string[] = []

export const HEALTH_ROUTES = [
  { path: '/health/identity', service: 'identity' },
  { path: '/health/presence', service: 'presence' },
  { path: '/health/academic', service: 'academic' },
  { path: '/health/hr', service: 'hr' },
  { path: '/health/student', service: 'student' },
] as const
