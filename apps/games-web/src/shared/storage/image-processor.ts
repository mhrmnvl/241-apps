export const MAX_IMAGE_FILE_BYTES = 10 * 1024 * 1024
export const MAX_IMAGE_DIMENSION = 1280
export const ALLOWED_IMAGE_TYPES = [
  'image/png',
  'image/jpeg',
  'image/webp',
] as const

export function validateImageFile(
  file: Pick<File, 'type' | 'size'>,
): { ok: true } | { ok: false; error: string } {
  if (!(ALLOWED_IMAGE_TYPES as readonly string[]).includes(file.type)) {
    return {
      ok: false,
      error: 'Format gambar harus PNG, JPG, atau WebP.',
    }
  }
  if (file.size > MAX_IMAGE_FILE_BYTES) {
    return {
      ok: false,
      error: 'Ukuran file gambar maksimal 10 MB.',
    }
  }
  return { ok: true }
}

export function computeScaledDimensions(
  width: number,
  height: number,
  maxDim: number = MAX_IMAGE_DIMENSION,
): { width: number; height: number } {
  if (width <= 0 || height <= 0) return { width: 1, height: 1 }
  const largest = Math.max(width, height)
  if (largest <= maxDim) return { width, height }
  const ratio = maxDim / largest
  return {
    width: Math.max(1, Math.round(width * ratio)),
    height: Math.max(1, Math.round(height * ratio)),
  }
}

function readAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => {
      if (typeof reader.result === 'string') resolve(reader.result)
      else reject(new Error('Gagal membaca file gambar'))
    }
    reader.onerror = () => reject(new Error('Gagal membaca file gambar'))
    reader.readAsDataURL(file)
  })
}

function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image()
    image.onload = () => resolve(image)
    image.onerror = () => reject(new Error('Gambar tidak dapat dimuat'))
    image.src = src
  })
}

export async function processQuestionImage(
  file: File,
): Promise<{ ok: true; dataUrl: string } | { ok: false; error: string }> {
  const valid = validateImageFile(file)
  if (!valid.ok) return valid

  try {
    const rawUrl = await readAsDataUrl(file)
    const image = await loadImage(rawUrl)
    const { width, height } = computeScaledDimensions(
      image.naturalWidth || image.width,
      image.naturalHeight || image.height,
    )
    const canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    const ctx = canvas.getContext('2d')
    if (!ctx) return { ok: true, dataUrl: rawUrl }
    ctx.drawImage(image, 0, 0, width, height)
    const webp = canvas.toDataURL('image/webp', 0.82)
    if (webp.startsWith('data:image/webp')) {
      return { ok: true, dataUrl: webp }
    }
    return { ok: true, dataUrl: canvas.toDataURL('image/jpeg', 0.82) }
  } catch {
    return {
      ok: false,
      error: 'Gambar gagal diproses. Pastikan file tidak rusak.',
    }
  }
}
