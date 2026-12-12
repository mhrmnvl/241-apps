import { describe, expect, it } from 'vitest'
import {
  MAX_PORTAL_IMAGE_BYTES,
  extractFirstFile,
  validatePortalAttachment,
  validatePortalImage,
} from './imageUpload'

function makeFile(name: string, type: string, size: number): File {
  const file = new File(['x'], name, { type })
  Object.defineProperty(file, 'size', { value: size })
  return file
}

describe('imageUpload', () => {
  it('defines a 5 MB ceiling', () => {
    expect(MAX_PORTAL_IMAGE_BYTES).toBe(5 * 1024 * 1024)
  })

  it('validates allowed portal image MIME types and size limits', () => {
    for (const mime of ['image/jpeg', 'image/png', 'image/webp', 'image/gif']) {
      expect(
        validatePortalImage(
          makeFile('photo.bin', mime, MAX_PORTAL_IMAGE_BYTES),
        ),
      ).toBeNull()
    }

    expect(
      validatePortalImage(makeFile('doc.pdf', 'application/pdf', 1024)),
    ).toMatch(/format gambar/i)
    expect(validatePortalImage(makeFile('empty.png', 'image/png', 0))).toMatch(
      /kosong/i,
    )
    expect(
      validatePortalImage(
        makeFile('huge.webp', 'image/webp', MAX_PORTAL_IMAGE_BYTES + 1),
      ),
    ).toMatch(/5 MB/i)
  })

  it('allows PDF in addition to images for portal attachments within 5 MB', () => {
    expect(
      validatePortalAttachment(
        makeFile('surat.pdf', 'application/pdf', MAX_PORTAL_IMAGE_BYTES),
      ),
    ).toBeNull()
    expect(
      validatePortalAttachment(makeFile('poster.png', 'image/png', 2048)),
    ).toBeNull()

    expect(
      validatePortalAttachment(
        makeFile('archive.zip', 'application/zip', 1024),
      ),
    ).toMatch(/format berkas/i)
    expect(
      validatePortalAttachment(makeFile('empty.pdf', 'application/pdf', 0)),
    ).toMatch(/kosong/i)
    expect(
      validatePortalAttachment(
        makeFile('huge.pdf', 'application/pdf', MAX_PORTAL_IMAGE_BYTES + 1),
      ),
    ).toMatch(/5 MB/i)
  })

  it('extracts the first file from input change events and resets input value', () => {
    const file = makeFile('cover.webp', 'image/webp', 512)
    const target = { files: [file], value: 'C:\\fakepath\\cover.webp' }
    const event = new Event('change')
    Object.defineProperty(event, 'target', { value: target })

    expect(extractFirstFile(event)).toBe(file)
    expect(target.value).toBe('')

    const nullTargetEvent = new Event('change')
    Object.defineProperty(nullTargetEvent, 'target', { value: null })
    expect(extractFirstFile(nullTargetEvent)).toBeNull()

    const emptyEvent = new Event('change')
    Object.defineProperty(emptyEvent, 'target', {
      value: { files: [], value: 'a' },
    })
    expect(extractFirstFile(emptyEvent)).toBeNull()
  })
})
