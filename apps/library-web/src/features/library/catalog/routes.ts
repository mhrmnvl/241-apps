import type { RouteRecordRaw } from 'vue-router'

export const catalogRoutes: RouteRecordRaw[] = [
  {
    path: 'catalog',
    name: 'library-catalog',
    component: () => import('./views/CatalogListView.vue'),
    meta: {
      title: 'Katalog Buku',
      requiresAuth: true,
      requiredPermission: 'library-catalog.read',
      breadcrumbs: [{ title: 'Katalog Buku' }],
    },
  },
  {
    path: 'catalog/:id',
    name: 'library-title-detail',
    component: () => import('./views/TitleDetailView.vue'),
    meta: {
      title: 'Detail Judul Buku',
      requiresAuth: true,
      requiredPermission: 'library-catalog.read',
      breadcrumbs: [
        { title: 'Katalog Buku', href: '/catalog' },
        { title: 'Detail Judul' },
      ],
    },
  },
  {
    path: 'categories',
    name: 'library-categories',
    component: () => import('./views/CategoriesView.vue'),
    meta: {
      title: 'Kategori Buku',
      requiresAuth: true,
      requiredPermission: 'library-catalog.manage',
      breadcrumbs: [{ title: 'Kategori Buku' }],
    },
  },
]
