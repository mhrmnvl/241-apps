import type { RouteRecordRaw } from 'vue-router'

export const portalEmployeeMessageRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/employee-messages',
    name: 'admin-employee-messages',
    component: () => import('./views/EmployeeMessageListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-employee-messages.read',
      title: 'Pesan Guru',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Pesan Guru' }],
    },
  },
  {
    path: '/admin/employee-messages/new',
    name: 'admin-employee-message-new',
    component: () => import('./views/EmployeeMessageFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-employee-messages.create',
      title: 'Pesan Baru',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Pesan Baru' }],
    },
  },
  {
    path: '/admin/employee-messages/:id',
    name: 'admin-employee-message-edit',
    component: () => import('./views/EmployeeMessageFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-employee-messages.update',
      title: 'Ubah Pesan',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Ubah Pesan' }],
    },
  },
]
