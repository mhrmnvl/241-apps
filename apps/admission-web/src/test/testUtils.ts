import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia, setActivePinia } from 'pinia'
import type { Plugin } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import type { RouteRecordRaw, Router } from 'vue-router'

export function createTestQueryClient(): QueryClient {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
        gcTime: 0,
      },
      mutations: {
        retry: false,
      },
    },
  })
}

export function createTestPlugins(options?: {
  routes?: RouteRecordRaw[]
  queryClient?: QueryClient
}): {
  plugins: (Plugin | [Plugin, { queryClient: QueryClient }])[]
  queryClient: QueryClient
  router: Router | null
} {
  const pinia = createPinia()
  setActivePinia(pinia)
  const queryClient = options?.queryClient ?? createTestQueryClient()
  const router = options?.routes
    ? createRouter({ history: createMemoryHistory(), routes: options.routes })
    : null
  const plugins: (Plugin | [Plugin, { queryClient: QueryClient }])[] = [
    pinia,
    [VueQueryPlugin, { queryClient }],
  ]
  if (router) plugins.push(router)
  return { plugins, queryClient, router }
}
