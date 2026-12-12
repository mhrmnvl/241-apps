import {
  BriefcaseBusiness,
  Calculator,
  CalendarCheck,
  CalendarOff,
  CheckCircle2,
  ClipboardCheck,
  ClipboardList,
  Clock,
  Coins,
  FileBarChart,
  FileText,
  IdCard,
  LayoutDashboard,
  Lock,
  Receipt,
  ScanLine,
  Tablet,
  UserCheck,
  Users,
  Wallet,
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
        title: 'Dashboard',
        url: '/dashboard',
        icon: LayoutDashboard,
      },
    ],
  },
  {
    key: 'employee',
    label: 'Kepegawaian',
    items: [
      {
        title: 'Daftar Pegawai',
        url: '/staff',
        icon: Users,
        requiredPermission: 'employees.read',
      },
      {
        title: 'Akun Pegawai',
        url: '/staff/accounts',
        icon: IdCard,
        requiredPermission: 'employees.read',
      },
      {
        key: 'employee-reference',
        title: 'Referensi',
        url: '#',
        icon: BriefcaseBusiness,
        items: [
          {
            title: 'Jabatan',
            url: '/job-positions',
            requiredPermission: 'positions.read',
          },
          {
            title: 'Kategori Jabatan',
            url: '/job-categories',
            requiredPermission: 'positions.read',
          },
          {
            title: 'Jenis Kepegawaian',
            url: '/contract-types',
            requiredPermission: 'employment-types.read',
          },
        ],
      },
    ],
  },
  {
    key: 'presence',
    label: 'Presensi',
    items: [
      {
        title: 'Kehadiran Pegawai',
        url: '/attendance/employee-attendance',
        icon: ClipboardCheck,
        requiredPermission: 'presence-records.read',
      },
      {
        title: 'Rekap Bulanan',
        url: '/attendance/summary',
        icon: FileBarChart,
        requiredPermission: 'presence-records.read',
      },
      {
        title: 'Kehadiran Saya',
        url: '/attendance/my-attendance',
        icon: CalendarCheck,
        requiredPermission: 'presence-records.read-own',
      },
      {
        title: 'Izin & Cuti Saya',
        url: '/attendance/my-leave',
        icon: FileText,
        requiredPermission: 'leave-requests.read-own',
      },
      {
        title: 'Persetujuan Izin',
        url: '/attendance/leave-approvals',
        icon: CheckCircle2,
        requiredPermission: 'leave-requests.approve',
      },
      {
        title: 'Jenis Izin & Cuti',
        url: '/attendance/leave-types',
        icon: ClipboardList,
        requiredPermission: 'leave-types.read',
      },
      {
        title: 'Penugasan Pola Kerja',
        url: '/attendance/shift-assignments',
        icon: Clock,
        requiredPermission: 'work-patterns.read',
      },
      {
        title: 'Pola Kerja',
        url: '/attendance/shifts',
        icon: Clock,
        requiredPermission: 'work-patterns.read',
      },
      {
        title: 'Hari Libur',
        url: '/attendance/holidays',
        icon: CalendarOff,
        requiredPermission: 'non-working-days.read',
      },
      {
        title: 'Periode Kehadiran',
        url: '/attendance/periods',
        icon: Lock,
        requiredPermission: 'presence-records.read',
      },
      {
        title: 'Kartu Presensi',
        url: '/attendance/cards',
        icon: UserCheck,
        requiredPermission: 'presence-credentials.read',
      },
      {
        title: 'Perangkat Gerbang',
        url: '/attendance/devices',
        icon: Tablet,
        requiredPermission: 'presence-devices.read',
      },
      {
        title: 'Buka Kiosk',
        url: '/attendance/kiosk',
        icon: ScanLine,
        requiredPermission: 'presence-devices.read',
      },
    ],
  },
  {
    key: 'payroll',
    label: 'Penggajian',
    items: [
      {
        title: 'Slip Gaji Saya',
        url: '/payroll/my-payslip',
        icon: Receipt,
        requiredPermission: 'payroll-payslips.read-own',
      },
      {
        title: 'Perhitungan',
        url: '/payroll/runs',
        icon: Calculator,
        requiredPermission: 'payroll-runs.read',
      },
      {
        title: 'Gaji Pegawai',
        url: '/payroll/employee-salaries',
        icon: Wallet,
        requiredPermission: 'payroll-salaries.read',
      },
      {
        title: 'Komponen Gaji',
        url: '/payroll/components',
        icon: Coins,
        requiredPermission: 'payroll-components.read',
      },
    ],
  },
]
