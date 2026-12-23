import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'

export function notifyAssessmentError(
  err: unknown,
  fallback = 'Terjadi kesalahan. Silakan coba lagi.',
): string {
  const message = readServiceError(err, fallback)
  toast.error(message)
  return message
}
