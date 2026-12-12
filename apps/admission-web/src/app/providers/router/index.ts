import '@mts241alikhlash/web-shared/types/router'
import {
  authRoutes,
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteMeta, RouteRecordRaw } from 'vue-router'
import { announcementRoutes } from '@/features/admission/announcements/routes'
import { applicantRoutes } from '@/features/admission/applicant/routes'
import { applicationRoutes } from '@/features/admission/applications/routes'
import { bankAccountRoutes } from '@/features/admission/bank-accounts/routes'
import { decisionRoutes } from '@/features/admission/decisions/routes'
import { documentReviewRoutes } from '@/features/admission/document-reviews/routes'
import { documentTypeRoutes } from '@/features/admission/document-types/routes'
import { downloadRoutes } from '@/features/admission/downloads/routes'
import { enrollmentRoutes } from '@/features/admission/enrollments/routes'
import { landingRoutes } from '@/features/admission/landing/routes'
import { landingAdminRoutes } from '@/features/admission/landing-admin/routes'
import { lateDocumentRoutes } from '@/features/admission/late-documents/routes'
import { paymentRoutes } from '@/features/admission/payments/routes'
import { statsRoutes } from '@/features/admission/stats/routes'
import { waveRoutes } from '@/features/admission/waves/routes'
import {
  deniedRedirect,
  effectivePermissions,
  resolveHomeRoute,
} from './homeRoute'

const guestAuthRoutes = authRoutes.filter((route) => route.name !== 'login')

export const routes: RouteRecordRaw[] = [
  ...landingRoutes,
  {
    path: '/login',
    name: 'login',
    component: () =>
      import('@/features/admission/auth/views/AdmissionLoginView.vue'),
    meta: { guestOnly: true, title: 'Masuk PSB' },
  },
  {
    path: '/register',
    name: 'register',
    redirect: { name: 'login', query: { signup: '1' } },
    meta: { guestOnly: true, title: 'Daftar PSB' },
  },
  ...guestAuthRoutes,
  {
    path: '/dashboard',
    name: 'dashboard',
    meta: { requiresAuth: true, title: 'Dashboard PSB' },
    redirect: () => {
      const store = useAuthStore()
      const permissions = effectivePermissions(store.user?.permissions ?? [])
      return resolveHomeRoute(permissions)
    },
  },
  {
    path: '/',
    component: () => import('@/layouts/AppLayout.vue'),
    children: [
      ...applicantRoutes,
      ...statsRoutes,
      ...applicationRoutes,
      ...paymentRoutes,
      ...documentReviewRoutes,
      ...lateDocumentRoutes,
      ...decisionRoutes,
      ...enrollmentRoutes,
      ...waveRoutes,
      ...bankAccountRoutes,
      ...documentTypeRoutes,
      ...downloadRoutes,
      ...announcementRoutes,
      ...landingAdminRoutes,
      ...profileRoutes,
    ],
  },
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: () => import('@/layouts/NotFoundPage.vue'),
    meta: { title: 'Halaman Tidak Ditemukan' },
  },
]

export function admissionRouteGuard(to: {
  path: string
  meta: RouteMeta
}): true | string | { name: string } {
  const store = useAuthStore()
  if (!store.user) {
    const hydrated = authSessionService.hydrateUser()
    if (hydrated) store.setUser(hydrated)
  }

  const hasSession = Boolean(store.user)
  const permissions = effectivePermissions(store.user?.permissions ?? [])

  if (to.meta.requiresAuth && !hasSession) {
    return { name: 'login' }
  }

  if (to.meta.guestOnly && hasSession) {
    return resolveHomeRoute(permissions)
  }

  if (
    to.meta.requiredPermission &&
    !permissions.includes(to.meta.requiredPermission)
  ) {
    return deniedRedirect(to.path, permissions)
  }

  if (
    to.meta.requiredAnyPermission?.length &&
    !to.meta.requiredAnyPermission.some((perm) => permissions.includes(perm))
  ) {
    return deniedRedirect(to.path, permissions)
  }

  return true
}

const router = createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior: () => ({ top: 0 }),
})

router.beforeEach((to) => admissionRouteGuard(to))

router.afterEach((to) => {
  const title = typeof to.meta.title === 'string' ? to.meta.title : null
  document.title = title
    ? `${title} — PSB MTs Persis 241`
    : 'PSB — MTs Persis 241 Al-Ikhlash'
})

export default router
