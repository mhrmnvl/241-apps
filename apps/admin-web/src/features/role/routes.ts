import type { RouteRecordRaw } from 'vue-router'

export const rolesRoutes: RouteRecordRaw[] = [
  {
    path: '/setting/role',
    name: 'Roles',
    component: () => import('./views/RolesView.vue'),
    meta: {
      title: 'Manajemen Role',
      requiresAuth: true,
      requiredPermission: 'roles.read',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Manajemen Role', href: '/setting/role' },
      ],
    },
  },
  {
    path: '/setting/role/create',
    name: 'RoleCreate',
    component: () => import('./views/RoleFormView.vue'),
    meta: {
      title: 'Tambah Role',
      requiresAuth: true,
      requiredPermission: 'roles.create',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Manajemen Role', href: '/setting/role' },
        { title: 'Tambah Role', href: '#' },
      ],
    },
  },
  {
    path: '/setting/role/:id/edit',
    name: 'RoleEdit',
    component: () => import('./views/RoleFormView.vue'),
    meta: {
      title: 'Ubah Role',
      requiresAuth: true,
      requiredPermission: 'roles.update',
      breadcrumbs: [
        { title: 'Pengaturan', href: '#' },
        { title: 'Manajemen Role', href: '/setting/role' },
        { title: 'Ubah Role', href: '#' },
      ],
    },
  },
]
