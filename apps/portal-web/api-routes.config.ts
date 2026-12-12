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
  portal: ['/portal', '/files'],
} as const satisfies Record<string, readonly string[]>

export type RoutedService = keyof typeof SERVICE_PREFIXES
export const UNROUTED_PREFIXES: readonly string[] = []
export const HEALTH_ROUTES = [
  { path: '/health/identity', service: 'identity' },
  { path: '/health/portal', service: 'portal' },
] as const
