import type { RouteRecordRaw } from 'vue-router'

export const presenceDeviceRoutes: RouteRecordRaw[] = [
  {
    path: '/attendance/devices',
    name: 'PresenceDevices',
    component: () => import('./views/DeviceListView.vue'),
    meta: {
      requiresAuth: true,
      title: 'Perangkat Gerbang',
      requiredPermission: 'presence-devices.read',
      breadcrumbs: [
        { title: 'Beranda', href: '/dashboard' },
        { title: 'Perangkat Gerbang' },
      ],
    },
  },
]
