import type { RouteRecordRaw } from 'vue-router'

export const assetRoutes: RouteRecordRaw[] = [
  {
    path: '/assets',
    name: 'inventory-assets',
    component: () => import('./views/AssetListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-assets.read',
      title: 'Daftar Aset',
      description: 'Kelola dan pantau seluruh data aset sekolah.',
      breadcrumbs: [
        { title: 'Inventaris', href: '#' },
        { title: 'Daftar Aset' },
      ],
    },
  },
  {
    path: '/assets/create',
    name: 'inventory-assets-create',
    component: () => import('./views/AssetCreateView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-assets.create',
      title: 'Tambah Aset',
      description: 'Tambah data aset logistik sekolah baru.',
      breadcrumbs: [
        { title: 'Inventaris', href: '/assets' },
        { title: 'Daftar Aset', href: '/assets' },
        { title: 'Tambah Aset' },
      ],
    },
  },
  {
    path: '/assets/:id/edit',
    name: 'inventory-assets-edit',
    component: () => import('./views/AssetEditView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-assets.update',
      title: 'Ubah Detail Aset',
      description: 'Sesuaikan detail data aset logistik sekolah.',
      breadcrumbs: [
        { title: 'Inventaris', href: '/assets' },
        { title: 'Daftar Aset', href: '/assets' },
        { title: 'Ubah Detail Aset' },
      ],
    },
  },
  {
    path: '/assets/label-printing',
    name: 'inventory-assets-label-printing',
    component: () => import('./views/AssetLabelPrintView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-assets.read',
      title: 'Cetak Label',
      description: 'Pilih aset dan cetak label unit untuk ditempel.',
      breadcrumbs: [
        { title: 'Inventaris', href: '#' },
        { title: 'Cetak Label' },
      ],
    },
  },
]
