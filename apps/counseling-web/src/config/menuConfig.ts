import {
  DoorOpen,
  FileText,
  FolderArchive,
  HeartHandshake,
  LayoutDashboard,
  Scale,
  ShieldAlert,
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
    key: 'main',
    label: 'Utama',
    items: [
      {
        key: 'dashboard',
        title: 'Beranda',
        url: '/',
        icon: LayoutDashboard,
        requiredPermission: 'counseling-dashboard.read',
      },
      {
        key: 'students',
        title: 'Profil Pembinaan',
        url: '/students',
        icon: UserCheck,
        requiredPermission: 'counseling-dashboard.read',
      },
    ],
  },
  {
    key: 'guidance',
    label: 'Pembinaan & BK',
    items: [
      {
        key: 'incidents',
        title: 'Pelanggaran & Kesiangan',
        url: '/incidents',
        icon: ShieldAlert,
        requiredPermission: 'counseling-incidents.read',
      },
      {
        key: 'cases',
        title: 'Kasus Konseling',
        url: '/cases',
        icon: HeartHandshake,
        requiredPermission: 'counseling-cases.read',
      },
      {
        key: 'gate-passes',
        title: 'Izin Keluar-Masuk',
        url: '/gate-passes',
        icon: DoorOpen,
        requiredPermission: 'counseling-gate-passes.read',
      },
    ],
  },
  {
    key: 'correspondence',
    label: 'Surat & Arsip',
    items: [
      {
        key: 'letters',
        title: 'Surat Internal',
        url: '/letters',
        icon: FileText,
        requiredPermission: 'counseling-letters.read',
      },
      {
        key: 'activities',
        title: 'Arsip Kegiatan',
        url: '/activities',
        icon: FolderArchive,
        requiredPermission: 'counseling-activities.read',
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    items: [
      {
        key: 'ethics',
        title: 'Kode Etik Santri',
        url: '/ethics',
        icon: Scale,
        requiredPermission: 'counseling-ethics.read',
      },
      {
        key: 'letter-settings',
        title: 'Pengaturan Surat',
        url: '/letter-settings',
        icon: SlidersHorizontal,
        requiredPermission: 'counseling-letters.settings',
      },
    ],
  },
]
