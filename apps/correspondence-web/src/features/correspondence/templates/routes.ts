import type { RouteRecordRaw } from 'vue-router'

export const templatesRoutes: RouteRecordRaw[] = [
  {
    path: 'templates',
    name: 'correspondence-templates',
    component: () => import('./views/TemplatesView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'correspondence-categories.read',
      title: 'Kategori & Template · 241 Persuratan',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Kategori & Template' },
      ],
    },
  },
]
