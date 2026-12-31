import type { RouteRecordRaw } from 'vue-router'
import { EXPLORE_CATEGORIES } from './data/categories'

export const portalPublicExploreRoutes: RouteRecordRaw[] = [
  {
    path: 'explore',
    name: 'public-explore',
    component: () => import('./views/ExploreView.vue'),
    meta: { title: 'Ruang Jelajah', fullBleed: true },
  },
  ...EXPLORE_CATEGORIES.map(({ id, label }) => ({
    path: `explore/${id}`,
    name: `public-explore-${id}`,
    component: () => import('./views/ExploreCategoryView.vue'),
    props: { category: id },
    meta: { title: label, fullBleed: true },
  })),
]
