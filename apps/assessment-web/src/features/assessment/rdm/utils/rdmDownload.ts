import { ServiceRequestError } from '@/shared/api/clients'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'

const XLSX_MIME =
  'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'

export const RDM_PUSH_STEP_LABELS: Record<string, string> = {
  login: 'Login RDM',
  classes: 'Kelas RDM',
  template: 'Template RDM',
  import: 'Unggah nilai',
  rows: 'Membaca rapor RDM',
  send: 'Kirim di RDM',
  cancel: 'Batal kirim di RDM',
  weights: 'Bobot RDM',
  snapshot: 'Nilai wali kelas',
  match: 'Pencocokan siswa',
  compare: 'Cek nilai rapor',
}

export const RDM_RESEND_PREFIX = 'Nilai sudah dikirim di RDM.'

export function triggerBrowserDownload(blob: Blob, fileName: string): void {
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = fileName
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}

export function saveBase64Xlsx(base64: string, fileName: string): void {
  const decoded = atob(base64)
  const bytes = new Uint8Array(decoded.length)
  for (let i = 0; i < decoded.length; i += 1) {
    bytes[i] = decoded.charCodeAt(i)
  }
  triggerBrowserDownload(new Blob([bytes], { type: XLSX_MIME }), fileName)
}

export function parseAttachmentFilename(
  headerValue: string | null | undefined,
  fallback: string,
): string {
  if (!headerValue) return fallback

  const utf8Match = /filename\*\s*=\s*UTF-8''([^;]+)/i.exec(headerValue)
  if (utf8Match?.[1]) {
    try {
      return decodeURIComponent(utf8Match[1].trim())
    } catch {
      return utf8Match[1].trim()
    }
  }

  const quotedMatch = /filename\s*=\s*"([^"]+)"/i.exec(headerValue)
  if (quotedMatch?.[1]) return quotedMatch[1].trim()

  const bareMatch = /filename\s*=\s*([^;\s]+)/i.exec(headerValue)
  if (bareMatch?.[1]) return bareMatch[1].trim()

  return fallback
}

export function rdmErrorMessage(err: unknown, fallback: string): string {
  if (
    err instanceof ServiceRequestError &&
    [400, 403, 409, 502, 503].includes(err.response.status)
  ) {
    const raw = err.response.data.message
    const formatted = Array.isArray(raw)
      ? raw
          .map((item) => item.trim())
          .filter(Boolean)
          .join(', ')
      : typeof raw === 'string'
        ? raw.trim()
        : ''
    if (formatted.length > 0) return formatted
  }
  return assessmentErrorMessage(err, fallback)
}
