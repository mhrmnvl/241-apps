import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { toast } from 'vue-sonner'
import { incomingService } from '../services/incomingService'
import type { IncomingLetter, SaveIncomingLetterResult } from '../types'

export async function saveIncomingWithOptionalScan(
  saveLetter: () => Promise<IncomingLetter>,
  file: File | null,
  fallback: string,
): Promise<SaveIncomingLetterResult> {
  const saved = await saveLetter()
  if (!file) return { letter: saved, uploadError: null }
  try {
    const uploaded = await incomingService.uploadFile(saved.id, file)
    return { letter: uploaded, uploadError: null }
  } catch (error: unknown) {
    const uploadError =
      error instanceof Error
        ? error
        : new Error(readServiceError(error, fallback))
    return { letter: saved, uploadError }
  }
}

export async function downloadIncomingFileWithToast(
  letter: IncomingLetter,
): Promise<void> {
  try {
    const blob = await incomingService.downloadFile(letter.id)
    const filename =
      letter.fileOriginalName?.trim() || `surat-masuk-${letter.id}`
    downloadBlob(blob, filename)
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal mengunduh berkas scan.'))
  }
}
