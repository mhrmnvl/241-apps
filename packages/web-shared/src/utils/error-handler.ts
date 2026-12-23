import { academicErrors } from './academic-errors'
import { profileErrors } from './profile-errors'
import { serviceErrorMessage, serviceUnavailableMessage } from './service-error'

export type ErrorMapping = [test: (msg: string) => boolean, translation: string]

const ERROR_MAPPINGS: ErrorMapping[] = [
  [
    (m) => m.includes('invalid credentials'),
    'Email atau kata sandi yang Anda masukkan salah.',
  ],
  [
    (m) => m.includes('invalid or expired token'),
    'Sesi Anda sudah tidak valid. Silakan login kembali.',
  ],
  [
    (m) => m.includes('invalid token type'),
    'Token tidak valid. Silakan login kembali.',
  ],
  [
    (m) => m.includes('refresh token not found'),
    'Sesi tidak ditemukan. Silakan login kembali.',
  ],
  [
    (m) => m.includes('token reuse detected'),
    'Aktivitas mencurigakan terdeteksi. Sesi Anda telah dicabut, silakan login kembali.',
  ],
  [
    (m) => m.includes('user account is deactivated'),
    'Akun Anda telah dinonaktifkan. Hubungi administrator.',
  ],
  [
    (m) => m.includes('session expired or revoked'),
    'Sesi Anda telah kedaluwarsa atau dicabut. Silakan login kembali.',
  ],
  [
    (m) => m.includes('username already taken'),
    'Username tersebut sudah digunakan.',
  ],
  [(m) => m.includes('user not found'), 'Data pengguna tidak ditemukan.'],

  ...academicErrors,
  ...profileErrors,
  [
    (m) => m.includes('unauthorized'),
    'Anda tidak memiliki akses untuk melakukan aksi ini. Silakan login kembali.',
  ],
  [
    (m) => m.includes('forbidden'),
    'Aksi ini tidak diizinkan untuk peran Anda.',
  ],
  [
    (m) => m.includes('already exists') || m.includes('already taken'),
    'Data tersebut sudah terdaftar atau digunakan.',
  ],
  [
    (m) => m.includes('still in use') || m.includes('cannot be deleted'),
    'Data tidak bisa dihapus karena masih digunakan oleh data lain.',
  ],
  [
    (m) => m.includes('not found') || m.includes('does not exist'),
    'Data tidak ditemukan di sistem.',
  ],
  [
    (m) => m.includes('too many requests'),
    'Terlalu banyak permintaan. Silakan tunggu beberapa saat.',
  ],
]

export function translateKnownError(message: string): string | null {
  const lower = message.toLowerCase()
  const translation = ERROR_MAPPINGS.find(([test]) => test(lower))?.[1]
  if (translation === undefined) return null
  return translation === '__PASSTHROUGH__' ? message : translation
}

export function getIndonesianErrorMessage(
  err: unknown,
  fallback: string,
): string {
  if (!err) return fallback

  const axiosErr = err as {
    response?: { data?: { message?: string | string[] } }
    message?: string
    code?: string
  }
  const msg = axiosErr?.response?.data?.message ?? axiosErr?.message ?? ''

  if (Array.isArray(msg)) {
    return fallback
  }

  const outageStatus = (axiosErr?.response as { status?: number } | undefined)
    ?.status
  if (
    outageStatus === 502 ||
    outageStatus === 503 ||
    outageStatus === 504 ||
    axiosErr?.code === 'ERR_NETWORK'
  ) {
    return serviceUnavailableMessage(err)
  }

  if (outageStatus === 500) {
    return serviceErrorMessage(err)
  }

  if (typeof msg === 'string') {
    const translated = translateKnownError(msg)
    if (translated !== null) return translated
  }

  if (
    axiosErr?.code === 'ERR_NETWORK' ||
    axiosErr?.message === 'Network Error'
  ) {
    return 'Tidak dapat terhubung ke server. Periksa koneksi internet Anda.'
  }

  const status = (axiosErr?.response as { status?: number } | undefined)?.status
  if (status) {
    const statusMessages: Record<number, string> = {
      400: 'Permintaan tidak valid. Periksa kembali data yang Anda kirim.',
      401: 'Sesi Anda telah berakhir. Silakan login kembali.',
      403: 'Anda tidak memiliki izin untuk melakukan aksi ini.',
      404: 'Data yang diminta tidak ditemukan.',
      408: 'Permintaan melebihi batas waktu. Silakan coba lagi.',
      409: 'Data tersebut sudah ada atau konflik dengan data lain.',
      413: 'Ukuran file terlalu besar.',
      422: 'Data yang dikirim tidak dapat diproses. Periksa kembali isian Anda.',
      429: 'Terlalu banyak permintaan. Silakan tunggu beberapa saat.',
    }
    if (statusMessages[status]) return statusMessages[status]

    if (status === 502 || status === 503) {
      return serviceUnavailableMessage(err)
    }
  }

  return fallback
}
