// @vitest-environment happy-dom
import { useQueryClient } from '@tanstack/vue-query'
import { getActivePinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, inject } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { authConfig, authService, useAuthStore } from '../auth'
import { queryClient } from '../reference-data'
import { mountApp } from './mountApp'

const Page = defineComponent({
  setup() {
    const label = inject<string>('label', 'tanpa label')
    const sharesQueries = useQueryClient() === queryClient
    return () => h('p', `${label} ${String(sharesQueries)}`)
  },
})

function testRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Page },
      { path: '/open', component: Page, meta: { isPublic: true } },
    ],
  })
}

describe('mountApp', () => {
  beforeEach(() => {
    setActivePinia(undefined)
    document.body.innerHTML = '<div id="app"></div>'
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('configures sign-in, restores the session, then shows the route', async () => {
    const restore = vi
      .spyOn(authService, 'restoreSession')
      .mockImplementation(() => {
        expect(authConfig.value.ssoApp).toBe('employee')
        expect(document.querySelector('p')).toBeNull()
        return Promise.resolve(true)
      })

    await mountApp({
      router: testRouter(),
      auth: { ssoApp: 'employee' },
      setup: (app) => app.provide('label', 'halaman'),
    })

    await vi.waitFor(() =>
      expect(document.querySelector('#app p')?.textContent).toBe(
        'halaman true',
      ),
    )
    expect(restore).toHaveBeenCalledOnce()
  })

  it('still shows the app when the session cannot be restored', async () => {
    const failure = new Error('server mati')
    vi.spyOn(authService, 'restoreSession').mockRejectedValue(failure)
    const logged = vi.spyOn(console, 'error').mockReturnValue(undefined)

    await mountApp({ router: testRouter(), auth: {} })

    await vi.waitFor(() =>
      expect(document.querySelector('#app p')).not.toBeNull(),
    )
    expect(logged).toHaveBeenCalledWith(failure)
  })

  it('shows a public page without waiting for the session', async () => {
    vi.spyOn(authService, 'restoreSession').mockReturnValue(
      new Promise(() => undefined),
    )
    const router = testRouter()
    router.options.history.replace('/open')

    void mountApp({ router, auth: {} })

    await vi.waitFor(() =>
      expect(document.querySelector('#app p')).not.toBeNull(),
    )
  })

  it('has the stores ready while the session is restored', async () => {
    const user = {
      id: 'user-1',
      username: 'guru01',
      isActive: true,
      roles: [],
      permissions: ['portal-posts.read'],
    }
    vi.spyOn(authService, 'restoreSession').mockImplementation(() => {
      useAuthStore().setUser(user)
      return Promise.resolve(true)
    })
    const router = testRouter()
    const redirect = vi.fn(() => {
      expect(useAuthStore().user).toEqual(user)
      return '/'
    })
    router.addRoute({ path: '/dashboard', redirect })
    router.options.history.replace('/dashboard')

    await mountApp({ router, auth: {} })
    await router.isReady()

    expect(redirect).toHaveBeenCalled()
    expect(router.currentRoute.value.path).toBe('/')
  })

  it('makes stores available to the first route guard', async () => {
    vi.spyOn(authService, 'restoreSession').mockResolvedValue(false)
    const router = testRouter()
    const user = vi.fn(() => useAuthStore().user)
    router.beforeEach(() => {
      user()
      return true
    })

    await mountApp({ router, auth: {} })
    await router.isReady()

    expect(user).toHaveReturnedWith(null)
    expect(getActivePinia()).toBeDefined()
  })
})
