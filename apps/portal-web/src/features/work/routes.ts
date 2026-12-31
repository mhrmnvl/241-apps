import type { RouteRecordRaw } from 'vue-router'

export const portalWorkRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/works',
    name: 'admin-works',
    component: () => import('./views/WorkListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-works.read',
      title: 'Mading Siswa',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Mading Siswa' }],
    },
  },
  {
    path: '/admin/works/new',
    name: 'admin-work-new',
    component: () => import('./views/WorkFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-works.create',
      title: 'Karya Baru',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Karya Baru' }],
    },
  },
  {
    path: '/admin/works/:id',
    name: 'admin-work-edit',
    component: () => import('./views/WorkFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-works.update',
      title: 'Ubah Karya',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Ubah Karya' }],
    },
  },
]
