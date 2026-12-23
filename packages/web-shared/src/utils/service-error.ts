const OUTAGE_STATUSES = new Set([502, 503, 504])

const OFFLINE_MESSAGE =
  'Tidak dapat terhubung ke server. Periksa koneksi internet Anda.'
const TIMEOUT_MESSAGE = 'Server terlalu lama merespons. Silakan coba lagi.'
const OUTAGE_MESSAGE =
  'Salah satu layanan sedang tidak berjalan, jadi data ini belum bisa ditampilkan.'
const OUTAGE_MESSAGES = new Set([
  OFFLINE_MESSAGE,
  TIMEOUT_MESSAGE,
  OUTAGE_MESSAGE,
])

export const SERVICE_FAULT_MESSAGE =
  'Terjadi kesalahan pada server. Silakan coba lagi nanti.'

function readFailure(err: unknown) {
  const { code, message, response } = (err ?? {}) as {
    code?: string
    message?: string
    response?: { status?: number }
  }
  return {
    offline: code === 'ERR_NETWORK' || message === 'Network Error',
    status: response?.status ?? 0,
  }
}

export function isServiceUnavailable(err: unknown): boolean {
  const { offline, status } = readFailure(err)
  return offline || OUTAGE_STATUSES.has(status)
}

export function serviceUnavailableMessage(err: unknown): string {
  const { offline, status } = readFailure(err)
  if (offline) return OFFLINE_MESSAGE
  return status === 504 ? TIMEOUT_MESSAGE : OUTAGE_MESSAGE
}

export function isOutageMessage(message: string): boolean {
  return OUTAGE_MESSAGES.has(message)
}
