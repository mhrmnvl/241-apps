import {
  BarChart3,
  BookCheck,
  CalendarRange,
  ClipboardCheck,
  Clock,
  CreditCard,
  Download,
  FileCheck2,
  FileText,
  Globe,
  GraduationCap,
  Landmark,
  Megaphone,
  Settings,
  Users,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export const admissionMenuSections: MenuSection[] = [
  {
    key: 'applicant',
    label: 'Pendaftaran',
    requiredPermission: 'admissions.apply',
    items: [
      {
        title: 'Status Pendaftaran',
        url: '/registration',
        icon: ClipboardCheck,
      },
      {
        title: 'Formulir',
        url: '/registration/form',
        icon: FileText,
      },
    ],
  },
  {
    key: 'admin-psb',
    label: 'Admin PSB',
    requiredPermission: 'admissions.read',
    items: [
      {
        title: 'Dashboard',
        url: '/admin',
        icon: BarChart3,
      },
      {
        title: 'Pendaftar',
        url: '/admin/applicants',
        icon: Users,
      },
      {
        title: 'Gelombang',
        url: '/admin/waves',
        icon: CalendarRange,
        requiredPermission: 'admission-waves.read',
      },
      {
        title: 'Pengumuman',
        url: '/admin/announcements',
        icon: Megaphone,
        requiredPermission: 'admission-announcements.read',
      },
      {
        title: 'Rekening Pembayaran',
        url: '/admin/bank-accounts',
        icon: Landmark,
        requiredPermission: 'admission-bank-accounts.read',
      },
      {
        title: 'Jenis Berkas',
        url: '/admin/document-types',
        icon: FileCheck2,
        requiredPermission: 'admission-document-types.read',
      },
      {
        title: 'Unduhan',
        url: '/admin/downloads',
        icon: Download,
        requiredPermission: 'admission-downloads.read',
      },
      {
        title: 'Halaman Depan',
        url: '/admin/landing',
        icon: Globe,
        requiredPermission: 'admission-landing.read',
      },
      {
        title: 'Verifikasi Berkas',
        url: '/admin/document-reviews',
        icon: BookCheck,
        requiredPermission: 'admission-documents.read',
      },
      {
        title: 'Berkas Susulan',
        url: '/admin/late-documents',
        icon: Clock,
        requiredPermission: 'admission-late-documents.read',
      },
      {
        title: 'Keputusan',
        url: '/admin/decisions',
        icon: ClipboardCheck,
        requiredPermission: 'admission-decisions.read',
      },
      {
        title: 'Daftar Ulang',
        url: '/admin/enrollments',
        icon: GraduationCap,
        requiredPermission: 'admission-enrollments.read',
      },
      {
        title: 'Pembayaran',
        url: '/admin/payments',
        icon: CreditCard,
        requiredPermission: 'admission-payments.read',
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    requiredPermission: 'profiles.read',
    items: [
      {
        title: 'Sistem',
        url: '/profile',
        icon: Settings,
        items: [
          {
            title: 'Profil Saya',
            url: '/profile',
          },
        ],
      },
    ],
  },
]
