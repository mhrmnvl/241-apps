import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

export function extractAcademicError(error: unknown, fallback: string): string {
  if (error instanceof ServiceRequestError) {
    const raw = error.response.data.message
    if (Array.isArray(raw)) {
      const joined = raw
        .map((item) => item.trim())
        .filter((item) => item.length > 0)
        .join(', ')
      if (joined.length > 0) return joined
    }
  }
  return getIndonesianErrorMessage(error, fallback)
}
