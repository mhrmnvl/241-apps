import type { RouteRecordRaw } from 'vue-router'

export const referenceDataRoutes: RouteRecordRaw[] = [
  {
    path: '/categories',
    name: 'inventory-categories',
    component: () => import('./views/CategoryListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-reference-data.read',
      title: 'Kategori Aset',
      description: 'Klasifikasikan aset berdasarkan kategori.',
      breadcrumbs: [
        { title: 'Referensi', href: '#' },
        { title: 'Kategori Aset', href: '/categories' },
      ],
    },
  },
  {
    path: '/funding-sources',
    name: 'inventory-funding-sources',
    component: () => import('./views/FundingSourceListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-reference-data.read',
      title: 'Sumber Dana',
      description: 'Kelola data asal-usul sumber dana pembelian aset.',
      breadcrumbs: [
        { title: 'Referensi', href: '#' },
        { title: 'Sumber Dana', href: '/funding-sources' },
      ],
    },
  },
  {
    path: '/locations',
    name: 'inventory-locations',
    component: () => import('./views/LocationListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-reference-data.read',
      title: 'Daftar Lokasi',
      description: 'Kelola lokasi dan ruangan penempatan aset.',
      breadcrumbs: [
        { title: 'Referensi', href: '#' },
        { title: 'Daftar Lokasi', href: '/locations' },
      ],
    },
  },
  {
    path: '/conditions',
    name: 'inventory-conditions',
    component: () => import('./views/ConditionListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-reference-data.read',
      title: 'Kondisi Aset',
      description: 'Pantau status kelayakan dan kondisi fisik aset.',
      breadcrumbs: [
        { title: 'Referensi', href: '#' },
        { title: 'Kondisi Aset', href: '/conditions' },
      ],
    },
  },
  {
    path: '/statuses',
    name: 'inventory-statuses',
    component: () => import('./views/StatusListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'inventory-reference-data.read',
      title: 'Status Aset',
      description: 'Pantau status transaksi peminjaman aset.',
      breadcrumbs: [
        { title: 'Referensi', href: '#' },
        { title: 'Status Aset', href: '/statuses' },
      ],
    },
  },
]
