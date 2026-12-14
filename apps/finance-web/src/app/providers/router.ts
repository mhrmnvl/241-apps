import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { billsRoutes } from '@/features/finance/bills/routes'
import { budgetsRoutes } from '@/features/finance/budgets/routes'
import { dashboardRoutes } from '@/features/finance/dashboard/routes'
import { depositsRoutes } from '@/features/finance/deposits/routes'
import { feeConfigsRoutes } from '@/features/finance/fee-configs/routes'
import { integrationsRoutes } from '@/features/finance/integrations/routes'
import { journalsRoutes } from '@/features/finance/journals/routes'
import { paymentsRoutes } from '@/features/finance/payments/routes'
import { reportsRoutes } from '@/features/finance/reports/routes'
import { savingsRoutes } from '@/features/finance/savings/routes'
import { settingsRoutes } from '@/features/finance/settings/routes'
import { transactionsRoutes } from '@/features/finance/transactions/routes'
import { transfersRoutes } from '@/features/finance/transfers/routes'
import { myFinanceRoutes } from '@/features/my-finance/routes'

const LANDING_CANDIDATES: readonly {
  path: string
  anyOf: readonly string[]
}[] = [
  { path: '/', anyOf: ['finance-dashboards.read'] },
  { path: '/approvals', anyOf: ['finance-transactions.approve'] },
  { path: '/transactions', anyOf: ['finance-transactions.create'] },
  {
    path: '/bills',
    anyOf: [
      'finance-bills.create',
      'finance-bills.adjust',
      'finance-bills.void',
    ],
  },
  {
    path: '/payments',
    anyOf: ['finance-payments.create', 'finance-payments.void'],
  },
  {
    path: '/savings',
    anyOf: ['finance-savings.transact', 'finance-savings.void'],
  },
  { path: '/reports/cashbook', anyOf: ['finance-reports.read'] },
  { path: '/journals', anyOf: ['finance-journals.manage'] },
  { path: '/settings/funds', anyOf: ['finance-funds.manage'] },
  { path: '/settings/accounts', anyOf: ['finance-accounts.manage'] },
  { path: '/fee-configs', anyOf: ['finance-fee-configs.manage'] },
  {
    path: '/settings/periods',
    anyOf: ['finance-periods.close', 'finance-periods.reopen'],
  },
  { path: '/budgets', anyOf: ['finance-budgets.read'] },
  { path: '/integrations', anyOf: ['finance-integrations.post'] },
  { path: '/transfers', anyOf: ['finance-fund-transfers.manage'] },
  {
    path: '/my-finance',
    anyOf: ['finance-bills.read-own', 'finance-savings.read-own'],
  },
]

export function landingPath(permissions: readonly string[]): string {
  for (const candidate of LANDING_CANDIDATES) {
    if (candidate.anyOf.some((code) => permissions.includes(code))) {
      return candidate.path
    }
  }
  return '/profile'
}

export const appLayout = () => import('@/layouts/AppLayout.vue')

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: appLayout,
    children: [
      ...dashboardRoutes,
      ...billsRoutes,
      ...budgetsRoutes,
      ...depositsRoutes,
      ...feeConfigsRoutes,
      ...integrationsRoutes,
      ...journalsRoutes,
      ...paymentsRoutes,
      ...reportsRoutes,
      ...savingsRoutes,
      ...settingsRoutes,
      ...transactionsRoutes,
      ...transfersRoutes,
      ...myFinanceRoutes,
      ...profileRoutes,
    ],
  },
  ...ssoAuthRoutes,
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: () => import('@/layouts/NotFoundPage.vue'),
    meta: { title: 'Halaman Tidak Ditemukan' },
  },
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export function financeRouteGuard(
  to: Pick<RouteLocationNormalized, 'path' | 'meta'>,
) {
  const store = useAuthStore()
  if (!store.user) {
    const user = authSessionService.hydrateUser()
    if (user) store.setUser(user)
  }

  const hasSession = Boolean(store.user)

  if (to.meta.requiresAuth && !hasSession) {
    return { name: 'login' }
  }

  if (to.meta.guestOnly && hasSession) {
    return { path: landingPath(store.user?.permissions ?? []) }
  }

  const requiredPermission = to.meta.requiredPermission
  const requiredAnyPermission = to.meta.requiredAnyPermission
  if (requiredPermission || requiredAnyPermission?.length) {
    const user = store.user
    if (!user) return { name: 'login' }
    const userPermissions = user.permissions ?? []
    const allowed = requiredPermission
      ? userPermissions.includes(requiredPermission)
      : (requiredAnyPermission ?? []).some((code) =>
          userPermissions.includes(code),
        )

    if (!allowed) {
      const target = landingPath(userPermissions)
      return target === to.path ? { path: '/profile' } : { path: target }
    }
  }

  return true
}

router.beforeEach(financeRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
