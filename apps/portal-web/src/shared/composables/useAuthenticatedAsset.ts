import { getCurrentScope, onScopeDispose, readonly, ref, type Ref } from 'vue'

export interface UseAuthenticatedAssetOptions {
  immediate?: boolean
}

export interface UseAuthenticatedAssetResult {
  objectUrl: Readonly<Ref<string | null>>
  loading: Readonly<Ref<boolean>>
  error: Readonly<Ref<unknown>>
  reload: () => Promise<string | null>
  clear: () => void
}

export function useAuthenticatedAsset(
  fetcher: () => Promise<Blob | null>,
  options: UseAuthenticatedAssetOptions = {},
): UseAuthenticatedAssetResult {
  const objectUrl = ref<string | null>(null)
  const loading = ref(false)
  const error = ref<unknown>(null)

  let requestToken = 0
  let disposed = false

  function revokeCurrent(): void {
    if (objectUrl.value) {
      URL.revokeObjectURL(objectUrl.value)
      objectUrl.value = null
    }
  }

  async function reload(): Promise<string | null> {
    if (disposed) return null
    const token = ++requestToken
    loading.value = true
    error.value = null

    try {
      const blob = await fetcher()
      if (disposed || token !== requestToken) {
        return null
      }
      if (!blob) {
        revokeCurrent()
        return null
      }
      const nextUrl = URL.createObjectURL(blob)
      revokeCurrent()
      objectUrl.value = nextUrl
      return nextUrl
    } catch (caught) {
      if (disposed || token !== requestToken) {
        return null
      }
      revokeCurrent()
      error.value = caught
      return null
    } finally {
      if (!disposed && token === requestToken) {
        loading.value = false
      }
    }
  }

  function clear(): void {
    requestToken += 1
    loading.value = false
    error.value = null
    revokeCurrent()
  }

  if (getCurrentScope()) {
    onScopeDispose(() => {
      disposed = true
      requestToken += 1
      revokeCurrent()
    })
  }

  if (options.immediate !== false) {
    void reload()
  }

  return {
    objectUrl: readonly(objectUrl),
    loading: readonly(loading),
    error: readonly(error),
    reload,
    clear,
  }
}
