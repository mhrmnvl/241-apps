import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'

const DEFAULT_FALLBACK = 'Terjadi kesalahan. Silakan coba lagi.'

export function assessmentErrorMessage(
  err: unknown,
  fallback = DEFAULT_FALLBACK,
): string {
  return readServiceError(err, fallback)
}

export function notifyAssessmentError(
  err: unknown,
  fallback = DEFAULT_FALLBACK,
): string {
  const message = assessmentErrorMessage(err, fallback)
  toast.error(message)
  return message
}
