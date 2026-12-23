import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

export function errorStatus(err: unknown): number | null {
  if (err instanceof ServiceRequestError) return err.response.status
  return null
}
