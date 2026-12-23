import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
} from '@mts241alikhlash/platform/auth'
import { landingPath, routes } from './routes'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const examRouteGuard = createRouteGuard({
  home: (permissions) => ({ path: landingPath(permissions) }),
  before: (to, permissions) =>
    to.path === '/' ? { path: landingPath(permissions) } : undefined,
})

router.beforeEach(examRouteGuard)

installRouteTitle(router)

export default router
