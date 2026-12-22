import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
} from '@mts241alikhlash/platform/auth'
import { routes } from './routes'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

export const assessmentRouteGuard = createRouteGuard({
  home: () => ({ name: 'dashboard' }),
})

router.beforeEach(assessmentRouteGuard)

installRouteTitle(router)

export default router
