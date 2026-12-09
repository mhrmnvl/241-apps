import type { RouteRecordRaw } from 'vue-router'

export const casesRoutes: RouteRecordRaw[] = [
  {
    path: 'cases',
    name: 'counseling-cases',
    component: () => import('./views/CasesView.vue'),
    meta: {
      title: 'Kasus Konseling · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-cases.read',
      breadcrumbs: [{ title: 'Kasus Konseling' }],
    },
  },
  {
    path: 'cases/:id',
    name: 'counseling-case-detail',
    component: () => import('./views/CaseDetailView.vue'),
    meta: {
      title: 'Detail Kasus · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-cases.read',
      breadcrumbs: [
        { title: 'Kasus Konseling', href: '/cases' },
        { title: 'Detail Kasus' },
      ],
    },
  },
]
