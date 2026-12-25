import {
  ArrowLeftRight,
  ClipboardCheck,
  Database,
  LayoutDashboard,
  Package,
  Printer,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const menuSections: MenuSection[] = [
  {
    key: 'main',
    label: 'Utama',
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
    key: 'assets',
    label: 'Manajemen Aset',
    requiredPermission: 'inventory-assets.read',
    items: [
      {
        key: 'assets',
        title: 'Daftar Aset',
        url: '/assets',
        icon: Package,
      },
      {
        key: 'label-printing',
        title: 'Cetak Label',
        url: '/assets/label-printing',
        icon: Printer,
      },
    ],
  },
  {
    key: 'circulation',
    label: 'Sirkulasi Aset',
    requiredPermission: 'inventory-loans.read',
    items: [
      {
        key: 'loans-group',
        title: 'Peminjaman',
        url: '#',
        icon: ArrowLeftRight,
        items: [
          {
            key: 'loans',
            title: 'Transaksi Peminjaman',
            url: '/loans',
          },
          {
            key: 'history',
            title: 'Riwayat Sirkulasi',
            url: '/history',
          },
        ],
      },
    ],
  },
  {
    key: 'approvals',
    label: 'Persetujuan',
    requiredPermission: 'inventory-approvals.read',
    items: [
      {
        key: 'approvals-group',
        title: 'Persetujuan',
        url: '#',
        icon: ClipboardCheck,
        items: [
          {
            key: 'approvals',
            title: 'Daftar Persetujuan',
            url: '/approvals',
          },
          {
            key: 'workflows',
            title: 'Alur Persetujuan',
            url: '/workflows',
            requiredPermission: 'inventory-approvals.create',
          },
        ],
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    requiredPermission: 'inventory-reference-data.read',
    items: [
      {
        key: 'reference-data',
        title: 'Referensi',
        url: '#',
        icon: Database,
        items: [
          {
            key: 'categories',
            title: 'Kategori Aset',
            url: '/categories',
          },
          {
            key: 'funding-sources',
            title: 'Sumber Dana',
            url: '/funding-sources',
          },
          {
            key: 'locations',
            title: 'Daftar Lokasi',
            url: '/locations',
          },
          {
            key: 'conditions',
            title: 'Kondisi Aset',
            url: '/conditions',
          },
          {
            key: 'statuses',
            title: 'Status Aset',
            url: '/statuses',
          },
        ],
      },
    ],
  },
]
