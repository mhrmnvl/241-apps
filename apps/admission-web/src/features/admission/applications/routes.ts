import type { RouteRecordRaw } from 'vue-router'

export const applicationRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/applicants',
    name: 'admin-applications',
    component: () => import('./views/ApplicationListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.read',
      title: 'Daftar Pendaftar',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Pendaftar', href: '/admin/applicants' },
      ],
    },
  },
  {
    path: '/admin/applicants/:id',
    name: 'admin-application-detail',
    component: () => import('./views/ApplicationDetailView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.read',
      title: 'Detail Pendaftar',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Pendaftar', href: '/admin/applicants' },
        { title: 'Detail' },
      ],
    },
  },
  {
    path: '/admin/applicants/:id/form',
    name: 'admin-application-form',
    component: () => import('./views/AdminApplicationFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.create',
      title: 'Formulir Pendaftar',
      breadcrumbs: [
        { title: 'Admin PPDB', href: '/admin' },
        { title: 'Pendaftar', href: '/admin/applicants' },
        { title: 'Formulir' },
      ],
    },
  },
]
