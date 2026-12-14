import type { RouteRecordRaw } from 'vue-router'
import { ssoAuthRoutes } from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { assessmentItemRoutes } from '@/features/assessment/assessment-item'
import { assessmentWeightRoutes } from '@/features/assessment/assessment-weight'
import { myDashboardRoutes } from '@/features/assessment/my-dashboard'

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: '/dashboard',
  },
  ...ssoAuthRoutes,
  {
    path: '/',
    component: () => import('@/layouts/AppLayout.vue'),
    children: [
      ...myDashboardRoutes,
      ...assessmentItemRoutes,
      ...assessmentWeightRoutes,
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
