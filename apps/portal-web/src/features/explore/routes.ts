import type { RouteRecordRaw } from 'vue-router'

export const portalPublicExploreRoutes: RouteRecordRaw[] = [
  {
    path: 'explore',
    name: 'public-explore',
    component: () => import('./views/ExploreView.vue'),
    meta: { title: 'Ruang Jelajah', fullBleed: true },
  },
]
