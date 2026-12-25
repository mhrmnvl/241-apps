import type { RouteRecordRaw } from 'vue-router'

export const landingRoutes: RouteRecordRaw[] = [
  {
    path: '/',
    name: 'landing',
    component: () => import('./views/LandingView.vue'),
    meta: { isPublic: true, title: 'Penerimaan Santri Baru' },
  },
  {
    path: '/admin/landing/preview',
    name: 'admin-landing-preview',
    component: () => import('./views/LandingPreviewView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'admission-landing.read',
      title: 'Pratinjau Halaman Depan',
    },
  },
]
