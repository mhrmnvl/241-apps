import { LayoutDashboard, WalletCards } from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { financeMenuItems } from './financeMenuItems'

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
        title: 'Dasbor Keuangan',
        url: '/',
        icon: LayoutDashboard,
        requiredPermission: 'finance-dashboards.read',
      },
    ],
  },
  {
    key: 'finance',
    label: 'Keuangan',
    items: financeMenuItems,
  },
  {
    key: 'personal',
    label: 'Portal Santri',
    items: [
      {
        key: 'my-finance',
        title: 'Keuangan Saya',
        url: '/my-finance',
        icon: WalletCards,
        requiredAnyPermission: [
          'finance-bills.read-own',
          'finance-savings.read-own',
        ],
      },
    ],
  },
]
