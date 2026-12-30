import { sectionHref } from '@/features/landing/data/landingSections'
import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'
import {
  createRouteGuard,
  installRouteTitle,
  ssoAuthRoutes,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { profileRoutes } from '@mts241alikhlash/platform/profile'
import { portalAgendaRoutes, portalPublicAgendaRoutes } from '@/features/agenda'
import { portalPublicExploreRoutes } from '@/features/explore'
import {
  portalGalleryRoutes,
  portalPublicGalleryRoutes,
} from '@/features/gallery'
import {
  portalHomepageAdminRoutes,
  portalHomeRoutes,
} from '@/features/homepage'
import { portalPageRoutes, portalPublicPageRoutes } from '@/features/page'
import { portalPostRoutes, portalPublicPostRoutes } from '@/features/post'
import {
  portalSchoolProfilePreviewRoutes,
  portalSchoolProfileRoutes,
} from '@/features/school-profile'
import { portalTaxonomyRoutes } from '@/features/taxonomy'
import { portalScrollBehavior } from './scrollBehavior'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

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

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: () => import('@/layouts/PublicLayout.vue'),
    meta: { isPublic: true },
    children: [
      ...portalHomeRoutes,
      ...portalPublicPostRoutes,
      ...portalPublicAgendaRoutes,
      ...portalPublicGalleryRoutes,
      ...portalPublicExploreRoutes,
      ...portalPublicPageRoutes,
    ],
  },
  ...ssoAuthRoutes,
  ...portalSchoolProfilePreviewRoutes,
  appShellRoute([
    ...portalPostRoutes,
    ...portalTaxonomyRoutes,
    ...portalPageRoutes,
    ...portalHomepageAdminRoutes,
    ...portalSchoolProfileRoutes,
    ...portalAgendaRoutes,
    ...portalGalleryRoutes,
    ...profileRoutes,
  ]),
  {
    path: '/dashboard',
    name: 'dashboard',
    redirect: () => adminLandingPath(useAuthStore().user?.permissions ?? []),
  },
  notFoundRoute,
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  scrollBehavior: portalScrollBehavior,
  routes,
})

export const portalRouteGuard = createRouteGuard({
  home: () => ({ name: 'portal-home' }),
})

router.beforeEach((to) => {
  if (to.name !== 'portal-home' || !to.hash) return
  const destination = sectionHref(to.hash.slice(1))
  if (!destination.startsWith('/#')) {
    return { path: destination.split('#')[0], hash: to.hash, query: to.query }
  }
})
router.beforeEach(portalRouteGuard)

installRouteTitle(router)

export default router
