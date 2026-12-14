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
  finance: [
    '/finance-accounts',
    '/finance-bills',
    '/finance-budgets',
    '/finance-cash-accounts',
    '/finance-cash-transfers',
    '/finance-dashboard',
    '/finance-fee-configs',
    '/finance-fund-transfers',
    '/finance-funds',
    '/finance-integrations',
    '/finance-journals',
    '/finance-payments',
    '/finance-periods',
    '/finance-references',
    '/finance-reports',
    '/finance-savings',
    '/finance-transactions',
    '/me/finance',
  ],
} as const satisfies Record<string, readonly string[]>

export type RoutedService = keyof typeof SERVICE_PREFIXES

export const UNROUTED_PREFIXES: readonly string[] = []

export const HEALTH_ROUTES = [
  { path: '/health/identity', service: 'identity' },
  { path: '/health/finance', service: 'finance' },
] as const
