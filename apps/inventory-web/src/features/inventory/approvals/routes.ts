import type { RouteRecordRaw } from 'vue-router'

export const approvalRoutes: RouteRecordRaw[] = [
  {
    path: '/workflows',
    name: 'inventory-workflows',
    component: () => import('./views/WorkflowListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-approvals.read',
      title: 'Alur Persetujuan',
      description: 'Kelola alur persetujuan peminjaman aset.',
      breadcrumbs: [
        { title: 'Inventaris', href: '#' },
        { title: 'Alur Persetujuan' },
      ],
    },
  },
  {
    path: '/approvals',
    name: 'inventory-approvals',
    component: () => import('./views/ApprovalListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-approvals.read',
      title: 'Daftar Persetujuan',
      description: 'Persetujuan pengajuan peminjaman aset sekolah.',
      breadcrumbs: [
        { title: 'Inventaris', href: '#' },
        { title: 'Daftar Persetujuan' },
      ],
    },
  },
]
