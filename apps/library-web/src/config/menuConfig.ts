import {
  ArrowLeftRight,
  BookCheck,
  BookOpen,
  ClipboardList,
  FolderKanban,
  LayoutDashboard,
  Receipt,
  SlidersHorizontal,
  UserCheck,
} from '@lucide/vue'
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
        url: '/',
        icon: LayoutDashboard,
        requiredPermission: 'library-dashboards.read',
      },
    ],
  },
  {
    key: 'personal',
    label: 'Pribadi',
    items: [
      {
        key: 'my-library',
        title: 'Pinjaman Saya',
        url: '/my-library',
        icon: BookCheck,
        requiredPermission: 'library-loans.read-own',
      },
    ],
  },
  {
    key: 'catalog',
    label: 'Koleksi',
    items: [
      {
        key: 'catalog',
        title: 'Katalog Buku',
        url: '/catalog',
        icon: BookOpen,
        requiredPermission: 'library-catalog.read',
      },
      {
        key: 'categories',
        title: 'Kategori Buku',
        url: '/categories',
        icon: FolderKanban,
        requiredPermission: 'library-catalog.manage',
      },
    ],
  },
  {
    key: 'circulation',
    label: 'Sirkulasi',
    items: [
      {
        key: 'circulation-desk',
        title: 'Meja Sirkulasi',
        url: '/circulation',
        icon: ArrowLeftRight,
        requiredPermission: 'library-loans.manage',
      },
      {
        key: 'loans',
        title: 'Daftar Pinjaman',
        url: '/loans',
        icon: ClipboardList,
        requiredPermission: 'library-loans.read',
      },
      {
        key: 'fines',
        title: 'Denda',
        url: '/fines',
        icon: Receipt,
        requiredPermission: 'library-fines.read',
      },
      {
        key: 'clearance',
        title: 'Bebas Pustaka',
        url: '/clearance',
        icon: UserCheck,
        requiredPermission: 'library-clearance.read',
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    items: [
      {
        key: 'policies',
        title: 'Kebijakan',
        url: '/policies',
        icon: SlidersHorizontal,
        requiredPermission: 'library-policies.read',
      },
    ],
  },
]
