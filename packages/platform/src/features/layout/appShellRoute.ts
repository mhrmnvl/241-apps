import type { RouteMeta, RouteRecordRaw } from 'vue-router'

export function appShellRoute(
  children: RouteRecordRaw[],
  meta?: RouteMeta,
): RouteRecordRaw {
  return {
    path: '/',
    component: () => import('./AppShellLayout.vue'),
    children,
    meta,
  }
}

export const notFoundRoute = {
  path: '/:pathMatch(.*)*',
  name: 'not-found',
  component: () => import('./NotFoundPage.vue'),
  meta: { title: 'Halaman Tidak Ditemukan' },
} satisfies RouteRecordRaw
