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
  counseling: [
    '/counseling-dashboard',
    '/counseling-students',
    '/counseling-ethics',
    '/counseling-incidents',
    '/counseling-cases',
    '/counseling-letters',
    '/counseling-letter-settings',
    '/counseling-signers',
    '/counseling-gate-passes',
    '/counseling-activities',
    '/counseling-attachments',
    '/counseling-references',
  ],
} as const satisfies Record<string, readonly string[]>

export type RoutedService = keyof typeof SERVICE_PREFIXES

export const UNROUTED_PREFIXES: readonly string[] = []

export const HEALTH_ROUTES = [
  { path: '/health/identity', service: 'identity' },
  { path: '/health/counseling', service: 'counseling' },
] as const
