import { QueryCache, QueryClient } from '@tanstack/vue-query'
import { notifyIfOutage } from '@mts241alikhlash/web-shared/utils/notify-outage'
import type { ReferenceListKey } from './types'

export const queryClient = new QueryClient({
  queryCache: new QueryCache({
    onError: (error, query) => {
      if (query.state.data === undefined) notifyIfOutage(error)
    },
  }),
  defaultOptions: {
    queries: {
      retry: 1,
      retryDelay: 400,
      refetchOnWindowFocus: false,
    },
  },
})

export const referenceQueryKey = (key: ReferenceListKey) =>
  ['reference', key] as const
