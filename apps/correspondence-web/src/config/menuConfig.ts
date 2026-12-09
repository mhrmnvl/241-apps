import {
  ClipboardList,
  FileText,
  Inbox,
  LayoutDashboard,
  Send,
  Settings,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const correspondenceMenuSections: MenuSection[] = [
  {
    key: 'overview',
    label: 'Ringkasan',
    items: [
      {
        key: 'dashboard',
        title: 'Dasbor',
        url: '/',
        icon: LayoutDashboard,
        requiredAnyPermission: [
          'correspondence-letters.read',
          'correspondence-incoming.read',
          'correspondence-dispositions.read',
        ],
      },
    ],
  },
  {
    key: 'correspondence',
    label: 'Persuratan',
    items: [
      {
        key: 'outgoing',
        title: 'Surat Keluar',
        url: '/outgoing',
        icon: Send,
        requiredPermission: 'correspondence-letters.read',
      },
      {
        key: 'incoming',
        title: 'Surat Masuk',
        url: '/incoming',
        icon: Inbox,
        requiredPermission: 'correspondence-incoming.read',
      },
    ],
  },
  {
    key: 'disposition',
    label: 'Disposisi',
    items: [
      {
        key: 'my-dispositions',
        title: 'Disposisi Saya',
        url: '/my-dispositions',
        icon: ClipboardList,
        requiredPermission: 'correspondence-dispositions.read-own',
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    items: [
      {
        key: 'templates',
        title: 'Kategori & Template',
        url: '/templates',
        icon: FileText,
        requiredPermission: 'correspondence-categories.read',
      },
      {
        key: 'settings',
        title: 'Pengaturan',
        url: '/settings',
        icon: Settings,
        requiredPermission: 'correspondence-settings.read',
      },
    ],
  },
]

export const menuSections = correspondenceMenuSections
