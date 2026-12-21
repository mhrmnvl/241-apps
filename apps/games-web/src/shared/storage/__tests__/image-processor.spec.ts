import { describe, expect, it } from 'vitest'
import {
  MAX_IMAGE_FILE_BYTES,
  computeScaledDimensions,
  processQuestionImage,
  validateImageFile,
} from '../image-processor'

describe('image-processor', () => {
  it('rejects non-image MIME types and files exceeding 10MB with Indonesian errors', async () => {
    const badType = validateImageFile({ type: 'application/pdf', size: 1024 })
    expect(badType.ok).toBe(false)
    if (!badType.ok) expect(badType.error).toMatch(/PNG|JPG|WebP/i)

    const tooBig = validateImageFile({
      type: 'image/png',
      size: MAX_IMAGE_FILE_BYTES + 1,
    })
    expect(tooBig.ok).toBe(false)
    if (!tooBig.ok) expect(tooBig.error).toMatch(/10\s?MB/i)

    const processed = await processQuestionImage(
      new File(['not-an-image'], 'dokumen.pdf', { type: 'application/pdf' }),
    )
    expect(processed.ok).toBe(false)
    if (!processed.ok) expect(processed.error).toMatch(/PNG|JPG|WebP/i)
  })

  it('scales oversized dimensions proportionally while preserving small images', () => {
    expect(computeScaledDimensions(2560, 1280)).toEqual({
      width: 1280,
      height: 640,
    })
    expect(computeScaledDimensions(800, 1600)).toEqual({
      width: 640,
      height: 1280,
    })
    expect(computeScaledDimensions(640, 480)).toEqual({
      width: 640,
      height: 480,
    })
  })
})
