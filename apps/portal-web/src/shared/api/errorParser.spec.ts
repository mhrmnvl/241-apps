import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { isConflictError, parseMissingFields } from './errorParser'

function makeServiceError(
  status: number,
  body: Record<string, unknown>,
  code?: string,
): ServiceRequestError {
  return new ServiceRequestError(status, body, code)
}

describe('errorParser', () => {
  describe('isConflictError', () => {
    it('returns true for 409 ServiceRequestError and 409 response-shaped errors', () => {
      expect(
        isConflictError(makeServiceError(409, { message: 'Conflict' })),
      ).toBe(true)
      expect(isConflictError({ response: { status: 409 } })).toBe(true)
    })

    it('returns false for non-409 statuses and non-error values', () => {
      expect(
        isConflictError(makeServiceError(422, { message: 'Invalid' })),
      ).toBe(false)
      expect(
        isConflictError(makeServiceError(404, { message: 'Not found' })),
      ).toBe(false)
      expect(isConflictError(new Error('boom'))).toBe(false)
      expect(isConflictError(null)).toBe(false)
      expect(isConflictError('409')).toBe(false)
    })
  })

  describe('parseMissingFields', () => {
    it('reads the names of the missing fields and skips anything else', () => {
      const err = makeServiceError(422, {
        code: 'INCOMPLETE_CONTENT',
        message: 'Incomplete content',
        data: { missingFields: ['summary', 'coverFileId', 123, null] },
      })

      expect(parseMissingFields(err)).toEqual(['summary', 'coverFileId'])
    })

    it('returns nothing for a refusal without missing fields', () => {
      expect(parseMissingFields(makeServiceError(422, { data: {} }))).toEqual(
        [],
      )
      expect(parseMissingFields(new Error('nope'))).toEqual([])
      expect(parseMissingFields(null)).toEqual([])
    })
  })
})
