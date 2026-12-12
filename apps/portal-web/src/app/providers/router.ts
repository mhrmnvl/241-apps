import '@mts241alikhlash/web-shared/types/router'
import { defineComponent } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
import {
  authSessionService,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { portalAgendaRoutes, portalPublicAgendaRoutes } from '@/features/agenda'
import {
  portalGalleryRoutes,
  portalPublicGalleryRoutes,
} from '@/features/gallery'
import { portalPageRoutes, portalPublicPageRoutes } from '@/features/page'
import { portalPostRoutes, portalPublicPostRoutes } from '@/features/post'
import { portalTaxonomyRoutes } from '@/features/taxonomy'
import { portalScrollBehavior } from './scrollBehavior'

declare module 'vue-router' {
  interface RouteMeta {
    fullBleed?: boolean
  }
}

const ADMIN_LANDING_CANDIDATES: readonly [string, string][] = [
  ['portal-posts.read', '/admin/news'],
  ['portal-agendas.read', '/admin/agenda'],
  ['portal-albums.read', '/admin/gallery'],
  ['portal-settings.read', '/admin/profile'],
  ['portal-pages.read', '/admin/pages'],
  ['portal-categories.read', '/admin/categories'],
  ['portal-tags.read', '/admin/tags'],
]

export function adminLandingPath(permissions: readonly string[]): string {
  for (const [permission, path] of ADMIN_LANDING_CANDIDATES) {
    if (permissions.includes(permission)) return path
  }
  return '/profile'
}

export const publicLayout = () => import('@/layouts/PublicLayout.vue')
export const appLayout = () => import('@/layouts/AppLayout.vue')

const PortalHomePlaceholder = defineComponent({
  name: 'PortalHomePlaceholder',
  render: () => null,
})

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: publicLayout,
    children: [
      {
        path: '',
        name: 'portal-home',
        component: PortalHomePlaceholder,
        meta: {
          title: 'MTs Persis 241 Al-Ikhlash',
          fullBleed: true,
        },
      },
      ...portalPublicPostRoutes,
      ...portalPublicAgendaRoutes,
      ...portalPublicGalleryRoutes,
      ...portalPublicPageRoutes,
    ],
  },
  ...ssoAuthRoutes,
  {
    path: '/',
    component: appLayout,
    children: [
      ...portalPostRoutes,
      ...portalTaxonomyRoutes,
      ...portalPageRoutes,
      ...portalAgendaRoutes,
      ...portalGalleryRoutes,
      ...profileRoutes,
    ],
  },
  {
    path: '/dashboard',
    name: 'dashboard',
    redirect: () => adminLandingPath(useAuthStore().user?.permissions ?? []),
  },
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: () => import('@/layouts/NotFoundPage.vue'),
    meta: { title: 'Halaman Tidak Ditemukan' },
  },
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  scrollBehavior: portalScrollBehavior,
  routes,
})

export function portalRouteGuard(
  to: Pick<RouteLocationNormalized, 'path' | 'meta'>,
) {
  const store = useAuthStore()
  if (!store.user) {
    const user = authSessionService.hydrateUser()
    if (user) store.setUser(user)
  }

  const hasSession = Boolean(store.user)

  if (to.meta.requiresAuth && !hasSession) {
    return { name: 'login' }
  }

  if (to.meta.guestOnly && hasSession) {
    return { name: 'portal-home' }
  }

  const requiredPermission = to.meta.requiredPermission
  const requiredAnyPermission = to.meta.requiredAnyPermission
  if (requiredPermission || requiredAnyPermission?.length) {
    const user = store.user
    if (!user) return { name: 'login' }
    const userPermissions = user.permissions ?? []
    const allowed = requiredPermission
      ? userPermissions.includes(requiredPermission)
      : (requiredAnyPermission ?? []).some((code) =>
          userPermissions.includes(code),
        )
    if (!allowed) {
      return { name: 'portal-home' }
    }
  }

  return true
}

router.beforeEach(portalRouteGuard)

router.afterEach((to) => {
  const title = to.meta.title
  if (typeof title === 'string') document.title = title
})

export default router
