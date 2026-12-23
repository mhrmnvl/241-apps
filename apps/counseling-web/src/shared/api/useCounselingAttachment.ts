import { computed, toValue, watch } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useAuthenticatedAsset } from '@mts241alikhlash/web-shared/composables/useAuthenticatedAsset'
import { counselingClient, unwrapBlob } from '@/shared/api/clients'
import { extractCounselingError } from '@/shared/format'

export function useCounselingAttachment(
  attachmentId: MaybeRefOrGetter<string | null | undefined>,
) {
  const asset = useAuthenticatedAsset(
    () => {
      const id = toValue(attachmentId)
      if (!id) return Promise.resolve(null)
      return unwrapBlob(
        counselingClient.GET('/counseling-attachments/{id}/content', {
          params: { path: { id } },
          parseAs: 'blob',
        }),
      )
    },
    { immediate: false },
  )

  watch(
    () => toValue(attachmentId),
    () => {
      asset.clear()
      void asset.reload()
    },
    { immediate: true },
  )

  return {
    url: asset.objectUrl,
    loading: asset.loading,
    error: computed(() =>
      asset.error.value === null
        ? null
        : extractCounselingError(
            asset.error.value,
            'Gagal memuat berkas lampiran.',
          ),
    ),
    reload: asset.reload,
  }
}
