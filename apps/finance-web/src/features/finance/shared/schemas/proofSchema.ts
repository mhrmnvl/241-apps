export const MAX_PROOF_SIZE_BYTES = 5 * 1024 * 1024

const ALLOWED_PROOF_MIMES = new Set([
  'application/pdf',
  'image/jpeg',
  'image/png',
])

const ALLOWED_PROOF_EXTENSIONS = /\.(pdf|jpe?g|png)$/i

export function validateProofFileSelection(file: File): string | null {
  if (file.size <= 0) {
    return 'Berkas bukti tidak boleh kosong.'
  }
  if (file.size > MAX_PROOF_SIZE_BYTES) {
    return 'Ukuran berkas bukti maksimal 5 MB.'
  }
  const mimeOk = file.type
    ? ALLOWED_PROOF_MIMES.has(file.type)
    : ALLOWED_PROOF_EXTENSIONS.test(file.name)
  if (!mimeOk) {
    return 'Format berkas harus PDF, JPG, atau PNG.'
  }
  return null
}
