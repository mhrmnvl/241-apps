import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { toast } from 'vue-sonner'
import { outgoingService } from '../services/outgoingService'
import type { OutgoingLetter } from '../types'

export async function triggerArchiveDownload(
  id: string,
  fallbackName?: string | null,
): Promise<void> {
  const blob = await outgoingService.downloadArchiveFile(id)
  const filename = fallbackName?.trim() || `arsip-surat-${id}`
  downloadBlob(blob, filename)
}

export async function downloadLetterArchiveWithToast(
  letter: OutgoingLetter,
): Promise<void> {
  try {
    await triggerArchiveDownload(letter.id, letter.archiveFileOriginalName)
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal mengunduh berkas arsip.'))
  }
}
