import { readFailure } from '@mts241alikhlash/web-shared/utils/error-reader'

export function isConflictError(err: unknown): boolean {
  return readFailure(err).status === 409
}

export function parseMissingFields(err: unknown): string[] {
  const { missingFields } = readFailure(err).data
  if (!Array.isArray(missingFields)) return []
  return missingFields.filter(
    (item): item is string => typeof item === 'string',
  )
}
