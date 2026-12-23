import {
  Building2,
  Droplet,
  FolderOpen,
  KeyRound,
  LayoutDashboard,
  ListChecks,
  ScrollText,
  Shield,
  Users,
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
  {
    key: 'institution',
    label: 'Kelembagaan',
    items: [
      {
        key: 'school-unit',
        title: 'Profil Sekolah',
        url: '/school-unit',
        icon: Building2,
        requiredPermission: 'school-units.read',
      },
      {
        key: 'school-unit-types',
        title: 'Jenis Satuan Pendidikan',
        url: '/setting/school-unit-type',
        icon: ListChecks,
        requiredPermission: 'school-units.read',
      },
    ],
  },
  {
    key: 'reference',
    label: 'Data Referensi',
    items: [
      {
        key: 'religions',
        title: 'Agama',
        url: '/setting/religion',
        icon: ListChecks,
        requiredPermission: 'religions.read',
      },
      {
        key: 'blood-types',
        title: 'Golongan Darah',
        url: '/setting/blood-type',
        icon: Droplet,
        requiredPermission: 'blood-types.read',
      },
    ],
  },
  {
    key: 'files',
    label: 'Berkas',
    items: [
      {
        key: 'files-list',
        title: 'Berkas & Dokumen',
        url: '/documents',
        icon: FolderOpen,
        requiredPermission: 'files.read',
      },
    ],
  },
  {
    key: 'audit',
    label: 'Audit',
    items: [
      {
        key: 'audit-logs',
        title: 'Log Aktivitas',
        url: '/setting/audit-log',
        icon: ScrollText,
        requiredPermission: 'audit-logs.read',
      },
    ],
  },
]
