import { queryClient, referenceQueryKey } from '../client'
import { REFERENCE_EXPIRY_MS } from '../constants'
import type { ReferenceListKey, ReferenceListStatus } from '../types'

export function useReferenceList() {
  async function read<T>(
    key: ReferenceListKey,
    fetcher: () => Promise<T>,
  ): Promise<T> {
    return queryClient.fetchQuery({
      queryKey: referenceQueryKey(key),
      queryFn: fetcher,
      staleTime: REFERENCE_EXPIRY_MS[key],
      gcTime: Infinity,
    })
  }

  function invalidate(key: ReferenceListKey) {
    void queryClient.invalidateQueries({ queryKey: referenceQueryKey(key) })
  }

  function clear() {
    queryClient.clear()
  }

  function statusOf(key: ReferenceListKey): ReferenceListStatus {
    const state = queryClient.getQueryState(referenceQueryKey(key))
    if (!state) return 'idle'
    if (state.fetchStatus === 'fetching') return 'loading'
    if (state.status === 'error') return 'failed'
    if (state.status === 'success') return 'ready'
    return 'idle'
  }

  return { read, invalidate, clear, statusOf }
}
