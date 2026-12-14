import { toast } from 'vue-sonner'
import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import {
  isServiceUnavailable,
  serviceUnavailableMessage,
  unavailableServiceLabel,
} from '@mts241alikhlash/web-shared/utils/service-error'

const ASSESSMENT_PREFIXES = new Set([
  '/homeroom',
  '/final-scores',
  '/cocurricular-scores',
  '/extracurricular-scores',
  '/exam-scores',
  '/exam-item-imports',
  '/report-card-formats',
])

interface ErrorShape {
  config?: { url?: string }
  response?: { status?: number }
}

function asErrorShape(err: unknown): ErrorShape {
  if (typeof err !== 'object' || err === null) return {}
  const record = err as Record<string, unknown>
  const config =
    typeof record.config === 'object' && record.config !== null
      ? (record.config as { url?: string })
      : undefined
  const response =
    typeof record.response === 'object' && record.response !== null
      ? (record.response as { status?: number })
      : undefined
  return { config, response }
}

function isLocalAssessmentPath(url: string | undefined): boolean {
  if (!url) return false
  const pathOnly = url.replace(/^[a-z]+:\/\/[^/]+/i, '').split(/[?#]/)[0]
  const first = pathOnly.replace(/^\/+/, '').split('/')[0]
  return Boolean(first) && ASSESSMENT_PREFIXES.has(`/${first}`)
}

export function assessmentErrorMessage(
  err: unknown,
  fallback = 'Terjadi kesalahan. Silakan coba lagi.',
): string {
  if (isServiceUnavailable(err) && !unavailableServiceLabel(err)) {
    const shape = asErrorShape(err)
    if (isLocalAssessmentPath(shape.config?.url)) {
      return shape.response?.status === 504
        ? 'Layanan Penilaian terlalu lama merespons. Silakan coba lagi.'
        : 'Layanan Penilaian sedang tidak berjalan, jadi data ini belum bisa ditampilkan.'
    }
    return serviceUnavailableMessage(err)
  }
  return getIndonesianErrorMessage(err, fallback)
}

export function notifyAssessmentError(
  err: unknown,
  fallback = 'Terjadi kesalahan. Silakan coba lagi.',
): string {
  const message = assessmentErrorMessage(err, fallback)
  toast.error(message)
  return message
}
