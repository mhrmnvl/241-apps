import type { RouteRecordRaw } from 'vue-router'

export const meRoutes: RouteRecordRaw[] = [
  {
    path: 'my-library',
    name: 'library-me',
    component: () => import('./views/MyLibraryView.vue'),
    meta: {
      title: 'Pinjaman Saya',
      requiresAuth: true,
      requiredPermission: 'library-loans.read-own',
      breadcrumbs: [{ title: 'Pinjaman Saya' }],
    },
  },
]
