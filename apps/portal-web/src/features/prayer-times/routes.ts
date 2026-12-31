import type { RouteRecordRaw } from 'vue-router'

export const portalPublicPrayerTimesRoutes: RouteRecordRaw[] = [
  {
    path: 'prayer-times',
    name: 'public-prayer-times',
    component: () => import('./views/PrayerTimesView.vue'),
    meta: { title: 'Jadwal Salat', fullBleed: true, keepsPosition: true },
  },
]
