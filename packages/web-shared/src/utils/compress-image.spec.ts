// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { compressImage, isCompressibleImage } from './compress-image'

const MB = 1024 * 1024
const close = vi.fn()
const drawn: number[][] = []
let encoded: { type: string; bytes: number }
let requested: string | undefined

function picture(name: string, type: string, bytes: number, head = '') {
  return new File([head, new Uint8Array(bytes - head.length)], name, { type })
}

function pictureOf(width: number, height: number) {
  vi.stubGlobal(
    'createImageBitmap',
    vi.fn(() => Promise.resolve({ width, height, close })),
  )
}

describe('compressImage', () => {
  beforeEach(() => {
    drawn.length = 0
    encoded = { type: 'image/jpeg', bytes: 500_000 }
    const context: Partial<CanvasRenderingContext2D> = {
      drawImage: (_: CanvasImageSource, ...box: number[]) => {
        drawn.push(box)
      },
    }
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      context as CanvasRenderingContext2D,
    )
    vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation(
      (done, type) => {
        requested = type
        done(new Blob([new Uint8Array(encoded.bytes)], { type: encoded.type }))
      },
    )
  })
  afterEach(() => {
    vi.restoreAllMocks()
    vi.unstubAllGlobals()
    close.mockClear()
  })

  it('makes a phone photo at most 2000 pixels and keeps its name', async () => {
    pictureOf(3000, 4000)
    const result = await compressImage(picture('KK.JPG', 'image/jpeg', 6 * MB))
    expect(drawn).toEqual([[0, 0, 1500, 2000]])
    expect(requested).toBe('image/jpeg')
    expect(result).toMatchObject({
      name: 'KK.JPG',
      type: 'image/jpeg',
      size: 500_000,
    })
    expect(close).toHaveBeenCalledOnce()
  })

  it('leaves a small picture alone, but not when it holds EXIF data', async () => {
    pictureOf(1500, 1000)
    const plain = picture('a.jpg', 'image/jpeg', 400_000)
    expect(await compressImage(plain)).toBe(plain)
    const tagged = picture('a.jpg', 'image/jpeg', 400_000, 'xxxxExif\0\0GPS')
    expect(await compressImage(tagged)).toMatchObject({ size: 500_000 })
  })

  it('keeps the original when the new file would not be smaller', async () => {
    pictureOf(1800, 1800)
    encoded = { type: 'image/png', bytes: 2 * MB }
    const stamp = picture('cap.png', 'image/png', 1.5 * MB)
    expect(await compressImage(stamp)).toBe(stamp)
  })

  it('renames the file when the browser writes another type', async () => {
    pictureOf(4000, 4000)
    encoded = { type: 'image/png', bytes: MB }
    const result = await compressImage(
      picture('foto.siswa.webp', 'image/webp', 3 * MB),
    )
    expect(result).toMatchObject({ name: 'foto.siswa.png', type: 'image/png' })
  })

  it('says so and gives nothing when the picture cannot be opened', async () => {
    const warn = vi.spyOn(toast, 'error')
    vi.stubGlobal(
      'createImageBitmap',
      vi.fn(() => Promise.reject(new Error('broken'))),
    )
    expect(await compressImage(picture('a.jpg', 'image/jpeg', 10))).toBeNull()
    expect(warn).toHaveBeenCalledWith(
      'Gambar tidak dapat diproses. Coba foto ulang atau unggah PDF.',
    )
  })

  it('passes other files and old browsers through', async () => {
    pictureOf(4000, 4000)
    for (const type of ['application/pdf', 'image/gif', 'image/svg+xml']) {
      const file = picture('a', type, 5 * MB)
      expect(await compressImage(file)).toBe(file)
    }
    vi.stubGlobal('createImageBitmap', undefined)
    expect(isCompressibleImage(picture('a.jpg', 'image/jpeg', 10))).toBe(false)
  })
})
