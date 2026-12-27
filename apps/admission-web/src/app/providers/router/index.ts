import '@mts241alikhlash/web-shared/types/router'
import {
  authRoutes,
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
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
import { effectivePermissions, resolveHomeRoute } from './homeRoute'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

const guestAuthRoutes = authRoutes.filter((route) => route.name !== 'login')
const staffLoginRoutes = ssoAuthRoutes
  .filter((route) => route.name === 'login')
  .map((route) => ({ ...route, path: '/login/staff', name: 'staff-login' }))

export const routes: RouteRecordRaw[] = [
  ...landingRoutes,
  {
    path: '/login',
    name: 'login',
    component: () =>
      import('@/features/admission/auth/views/AdmissionLoginView.vue'),
    meta: { guestOnly: true, title: 'Masuk PPDB' },
  },
  {
    path: '/register',
    name: 'register',
    redirect: { name: 'login', query: { signup: '1' } },
    meta: { guestOnly: true, title: 'Daftar PPDB' },
  },
  ...staffLoginRoutes,
  ...guestAuthRoutes,
  {
    path: '/dashboard',
    name: 'dashboard',
    meta: { requiresAuth: true, title: 'Dasbor PPDB' },
    redirect: () => {
      const { user } = useAuthStore()
      if (!user) return { name: 'login' }
      return resolveHomeRoute(effectivePermissions(user.permissions ?? []))
    },
  },
  appShellRoute([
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
  ]),
  notFoundRoute,
]

export const admissionRouteGuard = createRouteGuard({
  home: resolveHomeRoute,
  permissionsFor: effectivePermissions,
})

const router = createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior: () => ({ top: 0 }),
})

router.beforeEach(admissionRouteGuard)
installRouteTitle(router, (title) =>
  title ? `${title} · PPDB MTs Persis 241` : 'PPDB · MTs Persis 241 Al-Ikhlash',
)

export default router
