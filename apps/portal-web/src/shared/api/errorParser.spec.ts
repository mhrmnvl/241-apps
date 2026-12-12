import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  getPortalErrorMessage,
  isConflictError,
  parseCategoryInUseError,
  parseMissingFields,
} from './errorParser'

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
    it('reads top-level missingFields from 422 INCOMPLETE_CONTENT responses', () => {
      const err = makeServiceError(422, {
        statusCode: 422,
        code: 'INCOMPLETE_CONTENT',
        message: 'Konten belum lengkap untuk diterbitkan.',
        missingFields: ['summary', 'coverFileId', 'coverAltText'],
      })

      expect(parseMissingFields(err)).toEqual([
        'summary',
        'coverFileId',
        'coverAltText',
      ])
    })

    it('reads top-level missingFields on 422 even without explicit code and filters non-strings', () => {
      const err = makeServiceError(422, {
        message: 'Incomplete',
        missingFields: ['photos', 123, null, 'title'],
      })

      expect(parseMissingFields(err)).toEqual(['photos', 'title'])
    })

    it('returns empty array for non-422 errors, missing array, or legacy nested shape', () => {
      expect(
        parseMissingFields(makeServiceError(400, { missingFields: ['title'] })),
      ).toEqual([])
      expect(
        parseMissingFields(
          makeServiceError(422, {
            message: { missingFields: ['title'] },
          }),
        ),
      ).toEqual([])
      expect(parseMissingFields(new Error('nope'))).toEqual([])
      expect(parseMissingFields(null)).toEqual([])
    })
  })

  describe('parseCategoryInUseError', () => {
    it('reads top-level count and sampleTitles from 409 CATEGORY_IN_USE responses', () => {
      const err = makeServiceError(409, {
        statusCode: 409,
        code: 'CATEGORY_IN_USE',
        message: 'Category is still referenced by posts',
        count: 4,
        sampleTitles: ['Berita A', 'Berita B', 'Berita C'],
      })

      expect(parseCategoryInUseError(err)).toEqual({
        count: 4,
        sampleTitles: ['Berita A', 'Berita B', 'Berita C'],
      })
    })

    it('defaults missing sampleTitles to empty array and returns null for other conflicts', () => {
      const withoutSamples = makeServiceError(409, {
        code: 'CATEGORY_IN_USE',
        count: 2,
      })
      expect(parseCategoryInUseError(withoutSamples)).toEqual({
        count: 2,
        sampleTitles: [],
      })

      const otherConflict = makeServiceError(409, {
        code: 'VERSION_CONFLICT',
        message: 'Conflict',
      })
      expect(parseCategoryInUseError(otherConflict)).toBeNull()

      const wrongStatus = makeServiceError(400, {
        code: 'CATEGORY_IN_USE',
        count: 1,
        sampleTitles: ['X'],
      })
      expect(parseCategoryInUseError(wrongStatus)).toBeNull()
    })
  })

  describe('getPortalErrorMessage', () => {
    it('formats 409 CATEGORY_IN_USE with up to three sample titles', () => {
      const err = makeServiceError(409, {
        code: 'CATEGORY_IN_USE',
        message: 'Category in use',
        count: 5,
        sampleTitles: ['Satu', 'Dua', 'Tiga', 'Empat'],
      })

      expect(getPortalErrorMessage(err, 'Gagal menghapus kategori.')).toBe(
        'Kategori masih dipakai oleh 5 konten. Contoh: Satu, Dua, Tiga. Nonaktifkan kategori ini jika tidak ingin dipakai lagi.',
      )
    })

    it('formats 409 CATEGORY_IN_USE without sample titles when array is empty', () => {
      const err = makeServiceError(409, {
        code: 'CATEGORY_IN_USE',
        count: 2,
        sampleTitles: [],
      })

      expect(getPortalErrorMessage(err, 'Gagal menghapus kategori.')).toBe(
        'Kategori masih dipakai oleh 2 konten. Nonaktifkan kategori ini jika tidak ingin dipakai lagi.',
      )
    })

    it('returns backend message for 4xx ServiceRequestError when meaningful', () => {
      const err = makeServiceError(400, {
        message: 'Slug sudah digunakan oleh halaman lain.',
      })

      expect(getPortalErrorMessage(err, 'Gagal menyimpan.')).toBe(
        'Slug sudah digunakan oleh halaman lain.',
      )
    })

    it('falls back to Indonesian status or default fallback for generic English or unknown errors', () => {
      const conflict = makeServiceError(409, { message: 'Conflict' })
      expect(getPortalErrorMessage(conflict, 'Gagal menyimpan.')).toBe(
        'Data tersebut sudah ada atau konflik dengan data lain.',
      )

      expect(getPortalErrorMessage(new Error('unexpected'), 'Fallback.')).toBe(
        'Fallback.',
      )
    })
  })
})
