import { toast } from 'vue-sonner'

const MAX_SIDE = 2000
const MAX_UNTOUCHED_BYTES = 1024 * 1024
const EXIF_SEARCH_BYTES = 64 * 1024
const QUALITY = 0.85
const COMPRESSIBLE_TYPES = new Set(['image/jpeg', 'image/png', 'image/webp'])

export function isCompressibleImage(file: File): boolean {
  return (
    COMPRESSIBLE_TYPES.has(file.type) && typeof createImageBitmap === 'function'
  )
}

async function hasExif(file: File): Promise<boolean> {
  const head = await file.slice(0, EXIF_SEARCH_BYTES).arrayBuffer()
  return new TextDecoder('latin1').decode(head).includes('Exif\0\0')
}

function encode(
  bitmap: ImageBitmap,
  scale: number,
  type: string,
): Promise<Blob> {
  const canvas = document.createElement('canvas')
  canvas.width = Math.round(bitmap.width * scale)
  canvas.height = Math.round(bitmap.height * scale)
  const context = canvas.getContext('2d')
  if (!context) throw new Error('no canvas')
  context.imageSmoothingQuality = 'high'
  context.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => (blob ? resolve(blob) : reject(new Error('not encoded'))),
      type,
      QUALITY,
    )
  })
}

async function smallerCopy(file: File): Promise<File> {
  const bitmap = await createImageBitmap(file)
  try {
    const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height))
    const mustChange = scale < 1 || (await hasExif(file))
    if (!mustChange && file.size <= MAX_UNTOUCHED_BYTES) return file
    const blob = await encode(bitmap, scale, file.type)
    if (!mustChange && blob.size >= file.size) return file
    const name =
      blob.type === file.type
        ? file.name
        : `${file.name.replace(/\.[^.]*$/, '')}.${blob.type.split('/')[1]}`
    return new File([blob], name, { type: blob.type })
  } finally {
    bitmap.close()
  }
}

export async function compressImage(file: File): Promise<File | null> {
  if (!isCompressibleImage(file)) return file
  try {
    return await smallerCopy(file)
  } catch {
    toast.error('Gambar tidak dapat diproses. Coba foto ulang atau unggah PDF.')
    return null
  }
}
