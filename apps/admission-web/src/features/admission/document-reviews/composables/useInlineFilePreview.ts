import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { computed, onBeforeUnmount, ref, watch, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { standardDocumentFileName } from '@/shared/format'
import { getFileBlob } from '../../shared/api/referenceApi'
import type { ReviewDocumentSlotDto } from '../types'

export function useInlineFilePreview(
  activeSlot: Ref<ReviewDocumentSlotDto | null>,
  applicantName: Ref<string>,
) {
  const inlineUrl = ref<string | null>(null)
  const inlineLoading = ref(false)
  const inlineError = ref('')
  let inlineRequest = 0

  const inlineKind = computed<'image' | 'pdf' | 'other'>(() => {
    const mime = activeSlot.value?.document?.file.mimeType ?? ''
    if (mime.startsWith('image/')) return 'image'
    if (mime === 'application/pdf') return 'pdf'
    return 'other'
  })

  function releaseInline(): void {
    if (inlineUrl.value) URL.revokeObjectURL(inlineUrl.value)
    inlineUrl.value = null
  }

  async function loadInlinePreview(): Promise<void> {
    releaseInline()
    inlineError.value = ''
    const file = activeSlot.value?.document?.file
    const current = ++inlineRequest
    if (!file || inlineKind.value === 'other') {
      inlineLoading.value = false
      return
    }
    inlineLoading.value = true
    try {
      const blob = await getFileBlob(file.id)
      if (current !== inlineRequest) return
      inlineUrl.value = URL.createObjectURL(blob)
    } catch (err: unknown) {
      if (current === inlineRequest) {
        inlineError.value = readServiceError(
          err,
          'Gagal memuat pratinjau berkas.',
        )
      }
    } finally {
      if (current === inlineRequest) inlineLoading.value = false
    }
  }

  async function downloadActiveFile(): Promise<void> {
    const file = activeSlot.value?.document?.file
    if (!file || !activeSlot.value) return
    try {
      const blob = await getFileBlob(file.id, true)
      const name = standardDocumentFileName(
        activeSlot.value.name,
        applicantName.value,
        file.originalName,
      )
      downloadBlob(blob, name)
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengunduh berkas.'))
    }
  }

  watch(
    () => activeSlot.value?.document?.file.id,
    () => {
      void loadInlinePreview()
    },
    { immediate: true },
  )

  onBeforeUnmount(() => {
    inlineRequest++
    releaseInline()
  })

  return {
    inlineUrl,
    inlineLoading,
    inlineError,
    inlineKind,
    loadInlinePreview,
    downloadActiveFile,
  }
}
