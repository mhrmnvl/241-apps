import { KeyRound, LayoutDashboard, Shield, Users } from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const menuSections: MenuSection[] = [
  {
    key: 'overview',
    label: 'Ringkasan',
    items: [
      {
        key: 'dashboard',
        title: 'Dasbor',
        url: '/dashboard',
        icon: LayoutDashboard,
      },
    ],
  },
  {
    key: 'access',
    label: 'Akses & Pengguna',
    items: [
      {
        key: 'users',
        title: 'Kelola Pengguna',
        url: '/setting/user',
        icon: Users,
        requiredPermission: 'users.read',
      },
      {
        key: 'roles',
        title: 'Manajemen Role',
        url: '/setting/role',
        icon: Shield,
        requiredPermission: 'roles.read',
      },
      {
        key: 'permissions',
        title: 'Manajemen Permission',
        url: '/setting/permission',
        icon: KeyRound,
        requiredPermission: 'permissions.manage',
      },
    ],
  },
]
