import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { describe, expect, it } from 'vitest'
import { extractFirstFile, validateImageUpload } from './imageUpload'

describe('uploadFormData and imageUpload', () => {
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
})
