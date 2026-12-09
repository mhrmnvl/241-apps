import type { RouteRecordRaw } from 'vue-router'

export const myDispositionsRoutes: RouteRecordRaw[] = [
  {
    path: 'my-dispositions',
    name: 'correspondence-my-dispositions',
    component: () => import('./views/MyDispositionsView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-dispositions.read-own',
      title: 'Disposisi Saya · 241 Persuratan',
      breadcrumbs: [
        { title: 'Disposisi', href: '#' },
        { title: 'Disposisi Saya' },
      ],
    },
  },
]
