import type { RouteRecordRaw } from 'vue-router'

export const incidentsRoutes: RouteRecordRaw[] = [
  {
    path: 'incidents',
    name: 'counseling-incidents',
    component: () => import('./views/IncidentsView.vue'),
    meta: {
      title: 'Pelanggaran & Kesiangan · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-incidents.read',
      breadcrumbs: [{ title: 'Pelanggaran & Kesiangan' }],
    },
  },
  {
    path: 'incidents/:id',
    name: 'counseling-incident-detail',
    component: () => import('./views/IncidentDetailView.vue'),
    meta: {
      title: 'Detail Insiden · 241 BK & Kesantrian',
      requiresAuth: true,
      requiredPermission: 'counseling-incidents.read',
      breadcrumbs: [
        { title: 'Pelanggaran & Kesiangan', href: '/incidents' },
        { title: 'Detail Insiden' },
      ],
    },
  },
]
