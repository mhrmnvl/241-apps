import { onScopeDispose, ref, toValue, watch } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { counselingClient, unwrapBlob } from '@/shared/api/clients'
import { extractCounselingError } from '@/shared/format'

export function useAuthenticatedAsset(
  attachmentId: MaybeRefOrGetter<string | null | undefined>,
) {
  const url = ref<string | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)
  let requestSerial = 0
  let disposed = false

  function revokeCurrentUrl() {
    if (url.value) {
      URL.revokeObjectURL(url.value)
      url.value = null
    }
  }

  async function load(id: string | null | undefined): Promise<void> {
    requestSerial += 1
    const serial = requestSerial
    revokeCurrentUrl()
    error.value = null

    if (!id) {
      loading.value = false
      return
    }

    loading.value = true
    try {
      const blob = await unwrapBlob(
        counselingClient.GET('/counseling-attachments/{id}/content', {
          params: { path: { id } },
          parseAs: 'blob',
        }),
      )
      if (disposed || serial !== requestSerial) return
      url.value = URL.createObjectURL(blob)
    } catch (err) {
      if (disposed || serial !== requestSerial) return
      error.value = extractCounselingError(err, 'Gagal memuat berkas lampiran.')
    } finally {
      if (!disposed && serial === requestSerial) {
        loading.value = false
      }
    }
  }

  watch(
    () => toValue(attachmentId),
    (id) => {
      void load(id)
    },
    { immediate: true },
  )

  onScopeDispose(() => {
    disposed = true
    requestSerial += 1
    revokeCurrentUrl()
  })

  return {
    url,
    loading,
    error,
    reload: () => load(toValue(attachmentId)),
  }
}
