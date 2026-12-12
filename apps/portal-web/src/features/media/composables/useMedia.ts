import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { resolvePublicMediaUrl } from '@/shared/api/clients'
import { mediaApi } from '../api/mediaApi'
import type { MediaLibraryItem } from '../types'
import { rememberDraftMediaPreview } from './useDraftMediaPreviews'

export const PORTAL_MEDIA_QUERY_KEY = ['portal', 'media'] as const

export function usePortalMediaLibraryQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: PORTAL_MEDIA_QUERY_KEY,
    queryFn: () => mediaApi.listLibrary(),
    enabled: computed(() => toValue(enabled)),
    staleTime: 30_000,
  })
}

export function useUploadPortalMediaMutation() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: async (file: File): Promise<MediaLibraryItem> => {
      const uploaded = await mediaApi.upload(file)
      rememberDraftMediaPreview(uploaded.id, uploaded.url)
      return {
        id: uploaded.id,
        filename: uploaded.filename,
        originalName: uploaded.originalName,
        mimeType: uploaded.mimeType,
        sizeBytes: uploaded.sizeBytes,
        createdAt: uploaded.createdAt,
        previewUrl: uploaded.url,
        publicUrl: resolvePublicMediaUrl(uploaded.id),
      }
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: PORTAL_MEDIA_QUERY_KEY })
    },
  })
}
