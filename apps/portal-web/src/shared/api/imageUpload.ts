export const MAX_PORTAL_IMAGE_BYTES = 5 * 1024 * 1024

const ALLOWED_IMAGE_TYPES = new Set([
  'image/jpeg',
  'image/png',
  'image/webp',
  'image/gif',
])

const ALLOWED_ATTACHMENT_TYPES = new Set([
  ...ALLOWED_IMAGE_TYPES,
  'application/pdf',
])

interface FileInputTarget {
  files: FileList | readonly File[] | null
  value: string
}

function isFileInputTarget(
  target: EventTarget | null,
): target is EventTarget & FileInputTarget {
  return target !== null && 'files' in target && 'value' in target
}

export function validatePortalImage(file: File): string | null {
  if (!ALLOWED_IMAGE_TYPES.has(file.type)) {
    return 'Format gambar harus JPG, PNG, WebP, atau GIF.'
  }
  if (file.size === 0) {
    return 'Berkas gambar kosong atau tidak valid.'
  }
  if (file.size > MAX_PORTAL_IMAGE_BYTES) {
    return 'Ukuran gambar melebihi batas maksimal 5 MB.'
  }
  return null
}

export function validatePortalAttachment(file: File): string | null {
  if (!ALLOWED_ATTACHMENT_TYPES.has(file.type)) {
    return 'Format berkas harus PDF, JPG, PNG, WebP, atau GIF.'
  }
  if (file.size === 0) {
    return 'Berkas lampiran kosong atau tidak valid.'
  }
  if (file.size > MAX_PORTAL_IMAGE_BYTES) {
    return 'Ukuran berkas melebihi batas maksimal 5 MB.'
  }
  return null
}

export function extractFirstFile(event: Event): File | null {
  const target = event.target
  if (!isFileInputTarget(target)) {
    return null
  }
  const file = target.files?.[0] ?? null
  target.value = ''
  return file
}
