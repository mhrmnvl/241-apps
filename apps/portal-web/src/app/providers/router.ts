import {
  findSection,
  LANDING_SECTIONS,
} from '@/features/landing/data/landingSections'
import '@mts241alikhlash/web-shared/types/router'
import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized, RouteRecordRaw } from 'vue-router'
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
import { portalPublicPrayerTimesRoutes } from '@/features/prayer-times'
import { portalPostRoutes, portalPublicPostRoutes } from '@/features/post'
import {
  portalSchoolProfilePreviewRoutes,
  portalSchoolProfileRoutes,
} from '@/features/school-profile'
import { portalEmployeeMessageRoutes } from '@/features/employee-message'
import { portalStoryRoutes } from '@/features/story'
import { portalTaxonomyRoutes } from '@/features/taxonomy'
import { portalWorkRoutes } from '@/features/work'
import { portalScrollBehavior } from './scrollBehavior'
import { appShellRoute, notFoundRoute } from '@mts241alikhlash/platform/layout'

declare module 'vue-router' {
  interface RouteMeta {
    fullBleed?: boolean
    keepsPosition?: boolean
  }
}

const ADMIN_LANDING_CANDIDATES: readonly [string, string][] = [
  ['portal-posts.read', '/admin/news'],
  ['portal-agendas.read', '/admin/agenda'],
  ['portal-albums.read', '/admin/gallery'],
  ['portal-stories.read', '/admin/stories'],
  ['portal-works.read', '/admin/works'],
  ['portal-employee-messages.read', '/admin/employee-messages'],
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
      ...portalPublicPrayerTimesRoutes,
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
    ...portalEmployeeMessageRoutes,
    ...portalStoryRoutes,
    ...portalWorkRoutes,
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

const SECTION_PATHS = new Set(LANDING_SECTIONS.map(({ path }) => path))

export const portalRouteGuard = createRouteGuard({
  home: () => ({ name: 'portal-home' }),
})

export function redirectOldAddress(to: RouteLocationNormalized) {
  if (!to.hash || !SECTION_PATHS.has(to.path)) return
  const section = findSection(to.hash.slice(1))
  if (!section || section.path === to.path) return
  return {
    path: section.path,
    hash: section.isPage ? '' : to.hash,
    query: to.query,
  }
}

router.beforeEach(redirectOldAddress)
router.beforeEach(portalRouteGuard)

installRouteTitle(router)

export default router
