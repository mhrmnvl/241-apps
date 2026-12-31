import type { RouteRecordRaw } from 'vue-router'

export const portalStoryRoutes: RouteRecordRaw[] = [
  {
    path: '/admin/stories',
    name: 'admin-stories',
    component: () => import('./views/StoryListView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-stories.read',
      title: 'Cerita Warga',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Cerita Warga' }],
    },
  },
  {
    path: '/admin/stories/new',
    name: 'admin-story-new',
    component: () => import('./views/StoryFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-stories.create',
      title: 'Cerita Baru',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Cerita Baru' }],
    },
  },
  {
    path: '/admin/stories/:id',
    name: 'admin-story-edit',
    component: () => import('./views/StoryFormView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'portal-stories.update',
      title: 'Ubah Cerita',
      breadcrumbs: [{ title: 'Konten' }, { title: 'Ubah Cerita' }],
    },
  },
]
