import { toast } from 'vue-sonner'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import { outgoingService } from '../services/outgoingService'
import type { OutgoingLetter } from '../types'

export function downloadArchiveBlob(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}

export async function triggerArchiveDownload(
  id: string,
  fallbackName?: string | null,
): Promise<void> {
  const blob = await outgoingService.downloadArchiveFile(id)
  const filename = fallbackName?.trim() || `arsip-surat-${id}`
  downloadArchiveBlob(blob, filename)
}

export async function downloadLetterArchiveWithToast(
  letter: OutgoingLetter,
): Promise<void> {
  try {
    await triggerArchiveDownload(letter.id, letter.archiveFileOriginalName)
  } catch (error: unknown) {
    toast.error(
      extractCorrespondenceError(error, 'Gagal mengunduh berkas arsip.'),
    )
  }
}
