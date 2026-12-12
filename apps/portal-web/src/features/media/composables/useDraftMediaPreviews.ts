import { computed, reactive } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { resolvePublicMediaUrl } from '@/shared/api/clients'
import { usePortalMediaLibraryQuery } from './useMedia'

const PUBLIC_MEDIA_PATH_RE = /^\/portal\/public\/media\/([^/?#]+)/

const sessionPreviews = reactive(new Map<string, string>())

export function rememberDraftMediaPreview(fileId: string, url: string): void {
  const id = fileId.trim()
  const preview = url.trim()
  if (!id || !preview) return
  sessionPreviews.set(id, preview)
}

export function resetDraftMediaPreviewsForTest(): void {
  sessionPreviews.clear()
}

export function extractPortalMediaFileId(fileIdOrUrl: string): string | null {
  const trimmed = fileIdOrUrl.trim()
  if (!trimmed) return null
  const pathMatch = PUBLIC_MEDIA_PATH_RE.exec(trimmed)
  if (pathMatch?.[1]) {
    return decodeURIComponent(pathMatch[1])
  }
  if (!trimmed.includes('/') && !trimmed.includes(':')) {
    return trimmed
  }
  return null
}

export function useDraftMediaPreviews() {
  const { can } = useRoleGuard()
  const canReadLibrary = computed(() => can('portal-posts.read'))
  const libraryQuery = usePortalMediaLibraryQuery(canReadLibrary)

  const previewMap = computed(() => {
    const map = new Map<string, string>()
    for (const item of libraryQuery.data.value ?? []) {
      map.set(item.id, item.previewUrl)
    }
    for (const [id, url] of sessionPreviews.entries()) {
      map.set(id, url)
    }
    return map
  })

  function resolveMediaPreview(fileIdOrUrl: string, fallback?: string): string {
    const extractedId = extractPortalMediaFileId(fileIdOrUrl)
    if (extractedId) {
      const resolved = previewMap.value.get(extractedId)
      if (resolved) return resolved
      return fallback ?? resolvePublicMediaUrl(extractedId)
    }
    return fallback ?? fileIdOrUrl
  }

  return {
    previewMap,
    rememberPreview: rememberDraftMediaPreview,
    resolveMediaPreview,
  }
}
