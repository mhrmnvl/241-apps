import { describe, expect, it, vi } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { uploadFormData } from './clients'
import { extractCorrespondenceError } from './errorMessage'
import { extractFirstFile, validateImageUpload } from './imageUpload'
import { runRowDelete } from './rowDelete'

describe('extractCorrespondenceError', () => {
  it('maps all Rust correspondence SCREAMING_SNAKE_CASE error codes to Indonesian messages', () => {
    const codes = [
      'CATEGORY_CODE_EXISTS',
      'SEQUENCE_BELOW_USED',
      'SIGNER_INACTIVE_DEFAULT',
      'LETTER_IMMUTABLE',
      'LETTER_STATUS_INVALID',
      'LETTER_MODE_INVALID',
      'LETTER_CONCURRENT_MODIFICATION',
      'LETTER_CATEGORY_LOCKED',
      'LETTER_YEAR_LOCKED',
      'SIGNER_REQUIRED',
      'DECREE_SECTIONS_INVALID',
      'INCOMING_YEAR_LOCKED',
      'ASSIGNEE_NAME_REQUIRED',
      'EMPTY_FILE',
      'FILE_TOO_LARGE',
      'INVALID_FILE_TYPE',
      'DUPLICATE_RECORD',
      'INVALID_REFERENCE',
    ]

    for (const code of codes) {
      const error = new ServiceRequestError(409, {
        code,
        message: 'Raw backend message',
      })
      const message = extractCorrespondenceError(error, 'Fallback')
      expect(message).not.toBe('Fallback')
      expect(message).not.toBe('Raw backend message')
      expect(message.length).toBeGreaterThan(5)
    }
  })

  it('returns specific 4xx server message when error code is not in the code dictionary', () => {
    const error = new ServiceRequestError(400, {
      message: 'Perihal surat maksimal 300 karakter',
    })
    expect(extractCorrespondenceError(error, 'Fallback')).toBe(
      'Perihal surat maksimal 300 karakter',
    )
  })

  it('uses conflictFallback for generic 409 conflict messages and delegates 5xx/unknown errors to Indonesian error handler', () => {
    const genericConflict = new ServiceRequestError(409, {
      message: 'Conflict',
    })
    expect(
      extractCorrespondenceError(genericConflict, 'Fallback', {
        conflictFallback: 'Nomor urut konflik.',
      }),
    ).toBe('Nomor urut konflik.')

    const serverError = new ServiceRequestError(500, {
      message: 'Internal server error',
    })
    expect(extractCorrespondenceError(serverError, 'Fallback')).not.toBe(
      'Internal server error',
    )

    expect(
      extractCorrespondenceError(new Error('unexpected'), 'Fallback'),
    ).toBe('Fallback')
  })
})

describe('uploadFormData, imageUpload, and runRowDelete', () => {
  it('builds a FormData payload without casts for multipart file uploads', () => {
    const file = new File(['hello'], 'kop.png', { type: 'image/png' })
    const payload = uploadFormData(file)
    expect(payload.body).toEqual({ file: 'kop.png' })
    const form = payload.bodySerializer()
    expect(form).toBeInstanceOf(FormData)
    expect(form.get('file')).toBe(file)
  })

  it('validates allowed image types and file sizes and resets input value on extractFirstFile', () => {
    expect(
      validateImageUpload(new File(['ok'], 'logo.png', { type: 'image/png' })),
    ).toBeNull()
    expect(
      validateImageUpload(
        new File(['ok'], 'doc.pdf', { type: 'application/pdf' }),
      ),
    ).toContain('PNG, JPG, atau WebP')
    expect(
      validateImageUpload(new File([], 'empty.png', { type: 'image/png' })),
    ).toContain('kosong')

    const oversized = new File(
      [new Uint8Array(5 * 1024 * 1024 + 1)],
      'big.jpg',
      {
        type: 'image/jpeg',
      },
    )
    expect(validateImageUpload(oversized)).toContain('5 MB')

    const picked = new File(['x'], 'ttd.webp', { type: 'image/webp' })
    const target = { files: [picked], value: 'C:\\fakepath\\ttd.webp' }
    const event = new Event('change')
    Object.defineProperty(event, 'target', { value: target })
    expect(extractFirstFile(event)).toBe(picked)
    expect(target.value).toBe('')
  })

  it('toggles loading and closes alert only when runRowDelete succeeds', async () => {
    const closeAlert = vi.fn()
    const setLoading = vi.fn()

    await runRowDelete(() => Promise.resolve(), { closeAlert, setLoading })
    expect(setLoading.mock.calls).toEqual([[true], [false]])
    expect(closeAlert).toHaveBeenCalledTimes(1)

    closeAlert.mockClear()
    setLoading.mockClear()

    await runRowDelete(() => Promise.reject(new Error('boom')), {
      closeAlert,
      setLoading,
    })
    expect(setLoading.mock.calls).toEqual([[true], [false]])
    expect(closeAlert).not.toHaveBeenCalled()
  })
})
