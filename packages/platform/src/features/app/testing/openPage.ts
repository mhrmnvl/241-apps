import { readFileSync } from 'node:fs'
import { Toaster } from '@mts241alikhlash/ui/sonner'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { h } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import type { Router, RouteRecordRaw } from 'vue-router'
import { resetOutageNotifications } from '@mts241alikhlash/web-shared/utils/notify-outage'
import { useAuthStore } from '../../auth/stores/authStore'
import { provideAppShell } from '../../layout'
import { queryClient } from '../../reference-data'
import { readSampleResponses, REPOSITORY, SAMPLE_ID } from './sampleResponses'

export type Services = 'answer' | 'down'

export interface OpenedPage {
  text: string
  hasAlert: boolean
  hasToast: boolean
  requests: string[]
  problems: string[]
}

const PARAMETER = /:\w+(\([^)]*\))?[?*+]?/g
const PERMISSIONS = `${REPOSITORY}/services/identity-service/catalog/permissions.json`

const sampleResponse = readSampleResponses()
let services: Services = 'answer'
let requests: string[] = []
let waiting = 0

async function answer(input: RequestInfo | URL, init?: RequestInit) {
  const request = new Request(input, init)
  const { pathname } = new URL(request.url)
  requests.push(`${request.method} ${pathname}`)
  waiting += 1
  await Promise.resolve()
  waiting -= 1
  return services === 'down'
    ? Response.json({ statusCode: 503, message: 'down' }, { status: 503 })
    : sampleResponse(request.method, pathname)
}

globalThis.fetch = answer

function everyPermission(): string[] {
  const catalog = JSON.parse(readFileSync(PERMISSIONS, 'utf8')) as {
    code: string
  }[]
  return catalog.map(({ code }) => code)
}

const permissions = everyPermission()

function withoutShell(routes: readonly RouteRecordRaw[]): RouteRecordRaw[] {
  return routes.map((route) =>
    route.path === '/' && route.children
      ? ({
          ...route,
          component: () => Promise.resolve(RouterView),
        } as RouteRecordRaw)
      : route,
  )
}

export function pagePaths(router: Router): string[] {
  return router
    .getRoutes()
    .filter((route) => route.components && route.children.length === 0)
    .map((route) => route.path)
    .filter((path) => !/pathMatch|^\/oauth\/callback$/.test(path))
}

export async function openPage(
  router: Router,
  path: string,
  state: Services,
): Promise<OpenedPage> {
  services = state
  requests = []
  const problems: string[] = []
  queryClient.clear()
  queryClient.setDefaultOptions({ queries: { retry: false, retryDelay: 0 } })
  resetOutageNotifications()
  window.localStorage.clear()
  window.sessionStorage.clear()
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: SAMPLE_ID,
    username: 'pengguna',
    isActive: true,
    roles: [],
    permissions,
  })
  const pages = createRouter({
    history: createMemoryHistory(),
    routes: withoutShell(router.options.routes),
  })
  let isMoving = false
  const arrive = () => (isMoving = false)
  pages.beforeEach(() => {
    isMoving = true
  })
  pages.afterEach(arrive)
  pages.onError(arrive)
  await pages.push(path.replaceAll(PARAMETER, SAMPLE_ID))
  const wrapper = mount(
    {
      render: () => [h(TooltipProvider, null, () => h(RouterView)), h(Toaster)],
    },
    {
      attachTo: document.body,
      global: {
        plugins: [
          pinia,
          pages,
          [VueQueryPlugin, { queryClient }],
          { install: (app) => provideAppShell(app, { menuSections: [] }) },
        ],
        config: {
          errorHandler: (error) => problems.push(String(error)),
          warnHandler: (message) => problems.push(message),
        },
      },
    },
  )
  let before = ''
  for (let quiet = 0; quiet < 3;) {
    await new Promise((done) => setTimeout(done, 10))
    await flushPromises()
    const now = document.body.innerHTML
    const isLoading = isMoving || waiting > 0 || queryClient.isFetching() > 0
    quiet = !isLoading && now === before ? quiet + 1 : 0
    before = now
  }
  const opened = {
    text: document.body.textContent,
    hasAlert: document.querySelector('[role="alert"]') !== null,
    hasToast: document.querySelector('[data-sonner-toast]') !== null,
    requests: [...requests],
    problems,
  }
  wrapper.unmount()
  document.body.innerHTML = ''
  return opened
}
