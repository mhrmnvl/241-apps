import {
  AlertTriangle,
  Loader2,
  ShieldAlert,
  UserX,
  WifiOff,
} from '@lucide/vue'
import type { LucideIcon } from '@lucide/vue'

const TONES = {
  pending: 'bg-primary/10 text-primary ring-primary/15',
  failed: 'bg-destructive-soft text-destructive ring-destructive/15',
  refused: 'bg-warning-soft text-warning ring-warning/25',
}

interface StateText {
  heading: string
  description: string
  tone: string
  icon: LucideIcon
}

export type CallbackState =
  | 'working'
  | 'unknown-account'
  | 'outage'
  | 'incomplete'
  | 'signup-disabled'
  | 'staff-account'
  | 'sso-failed'

export const CALLBACK_STATES: Record<CallbackState, StateText> = {
  working: {
    heading: 'Menyelesaikan masuk',
    description: 'Mohon tunggu sebentar, kami sedang memverifikasi sesi Anda.',
    tone: TONES.pending,
    icon: Loader2,
  },
  incomplete: {
    heading: 'Melengkapi data',
    description:
      'Akun Anda aktif, tetapi data pendaftaran belum lengkap. Mengalihkan ke formulir.',
    tone: TONES.pending,
    icon: Loader2,
  },
  'unknown-account': {
    heading: 'Akun belum terdaftar',
    description:
      'Email Google ini belum terhubung ke akun mana pun. Hubungi admin sekolah untuk didaftarkan lebih dulu.',
    tone: TONES.refused,
    icon: UserX,
  },
  outage: {
    heading: 'Layanan tidak tersedia',
    description:
      'Sesi tidak dapat dipulihkan. Coba masuk lagi atau hubungi admin.',
    tone: TONES.failed,
    icon: WifiOff,
  },
  'signup-disabled': {
    heading: 'Pendaftaran dengan Google belum dibuka',
    description:
      'Pendaftaran akun baru sedang tidak dibuka. Hubungi admin sekolah untuk informasi pendaftaran.',
    tone: TONES.refused,
    icon: AlertTriangle,
  },
  'staff-account': {
    heading: 'Gunakan akun sekolah',
    description:
      'Akun Google ini milik staf. Masuk lewat tombol "Masuk sebagai staf".',
    tone: TONES.refused,
    icon: AlertTriangle,
  },
  'sso-failed': {
    heading: 'Sesi masuk tidak valid',
    description:
      'Tautan masuk sudah dipakai, kedaluwarsa, atau ditolak server. Silakan coba masuk lagi atau kembali ke Portal Akun.',
    tone: TONES.failed,
    icon: ShieldAlert,
  },
}
