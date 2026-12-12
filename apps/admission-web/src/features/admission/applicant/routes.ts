import type { RouteRecordRaw } from 'vue-router'

export const applicantRoutes: RouteRecordRaw[] = [
  {
    path: '/registration',
    name: 'applicant-dashboard',
    component: () => import('./views/ApplicantDashboardView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.apply',
      title: 'Pendaftaran Saya',
      breadcrumbs: [{ title: 'Pendaftaran Saya', href: '/registration' }],
    },
  },
  {
    path: '/registration/form',
    name: 'applicant-form',
    component: () => import('./views/ApplicationFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admissions.apply',
      title: 'Formulir Pendaftaran',
      breadcrumbs: [
        { title: 'Pendaftaran Saya', href: '/registration' },
        { title: 'Formulir Pendaftaran', href: '/registration/form' },
      ],
    },
  },
]
