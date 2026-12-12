import { onBeforeUnmount, ref } from 'vue'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'

export function useProfileMediaUrls() {
  const mediaUrls = ref<Record<string, string>>({})
  const loadingIds = ref<Record<string, boolean>>({})
  const failedIds = ref<Record<string, boolean>>({})
  const ownedObjectUrls = new Set<string>()
  const pendingIds = new Set<string>()
  let disposed = false

  function rememberUploadedUrl(fileId: string, url: string) {
    if (!url) return
    const nextFailed = { ...failedIds.value }
    delete nextFailed[fileId]
    failedIds.value = nextFailed
    mediaUrls.value = {
      ...mediaUrls.value,
      [fileId]: url,
    }
  }

  async function ensureMediaUrl(fileId: string | null | undefined) {
    if (!fileId) return
    if (mediaUrls.value[fileId] || pendingIds.has(fileId)) return

    pendingIds.add(fileId)
    loadingIds.value = {
      ...loadingIds.value,
      [fileId]: true,
    }
    const nextFailed = { ...failedIds.value }
    delete nextFailed[fileId]
    failedIds.value = nextFailed

    try {
      const blob = await schoolProfileAdminApi.fetchMediaBlob(fileId)
      if (disposed) return
      const objectUrl =
        typeof URL.createObjectURL === 'function'
          ? URL.createObjectURL(blob)
          : null
      if (disposed) {
        if (
          objectUrl?.startsWith('blob:') &&
          typeof URL.revokeObjectURL === 'function'
        ) {
          URL.revokeObjectURL(objectUrl)
        }
        return
      }
      if (objectUrl) {
        if (objectUrl.startsWith('blob:')) {
          ownedObjectUrls.add(objectUrl)
        }
        mediaUrls.value = {
          ...mediaUrls.value,
          [fileId]: objectUrl,
        }
      } else {
        failedIds.value = { ...failedIds.value, [fileId]: true }
      }
    } catch {
      if (!disposed) {
        failedIds.value = { ...failedIds.value, [fileId]: true }
      }
    } finally {
      pendingIds.delete(fileId)
      if (!disposed) {
        const nextLoading = { ...loadingIds.value }
        delete nextLoading[fileId]
        loadingIds.value = nextLoading
      }
    }
  }

  async function ensureMany(fileIds: readonly (string | null | undefined)[]) {
    const uniqueIds = [
      ...new Set(fileIds.filter((id): id is string => Boolean(id))),
    ]
    await Promise.all(uniqueIds.map((id) => ensureMediaUrl(id)))
  }

  function resolveUrl(
    fileId: string | null | undefined,
    builtInSrc?: string | null,
  ): string | null {
    if (fileId) {
      return mediaUrls.value[fileId] ?? null
    }
    return builtInSrc ?? null
  }

  function isLoading(fileId: string | null | undefined): boolean {
    return Boolean(fileId && loadingIds.value[fileId])
  }

  function hasFailed(fileId: string | null | undefined): boolean {
    return Boolean(
      fileId && failedIds.value[fileId] && !mediaUrls.value[fileId],
    )
  }

  function revokeAll() {
    disposed = true
    if (typeof URL.revokeObjectURL !== 'function') return
    for (const objectUrl of ownedObjectUrls) {
      URL.revokeObjectURL(objectUrl)
    }
    ownedObjectUrls.clear()
  }

  onBeforeUnmount(revokeAll)

  return {
    mediaUrls,
    rememberUploadedUrl,
    ensureMediaUrl,
    ensureMany,
    resolveUrl,
    isLoading,
    hasFailed,
    revokeAll,
  }
}
