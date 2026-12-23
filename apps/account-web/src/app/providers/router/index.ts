import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import {
  authRoutes,
  createRouteGuard,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { accountRoutes } from '@/features/account/routes'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    ...accountRoutes,
    ...ssoAuthRoutes.map((route) =>
      route.name === 'login' ? { ...route, path: '/masuk' } : route,
    ),
    ...authRoutes.filter(
      (route) =>
        route.name === 'forgot-password' || route.name === 'reset-password',
    ),
    {
      path: '/',
      component: () => import('@/layouts/AccountLayout.vue'),
      meta: { requiresAuth: true },
      children: [
        {
          path: '',
          name: 'launcher',
          component: () => import('@/features/account/views/LauncherView.vue'),
          meta: { requiresAuth: true, title: 'Aplikasi' },
        },
        ...profileRoutes,
      ],
    },
    {
      path: '/:pathMatch(.*)*',
      name: 'not-found',
      component: () => import('@/layouts/NotFoundPage.vue'),
      meta: { title: 'Halaman Tidak Ditemukan' },
    },
  ],
})

router.beforeEach(
  createRouteGuard({
    home: () => ({ name: 'launcher' }),
    before: () => (useAuthStore().user ? true : undefined),
    onUnauthenticated: (to) => ({
      name: 'login',
      query: { redirect: to.fullPath },
    }),
  }),
)

export default router
