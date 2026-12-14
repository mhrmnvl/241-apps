import type { RouteRecordRaw } from 'vue-router'

export const achievementRoutes: RouteRecordRaw[] = [
  {
    path: '/student/achievement',
    name: 'achievements',
    component: () => import('./views/AchievementView.vue'),
    meta: {
      requiresAuth: true,
      requiredPermission: 'achievements.read',
      title: 'Prestasi',
      breadcrumbs: [{ title: 'Kesiswaan', href: '#' }, { title: 'Prestasi' }],
    },
  },
]
