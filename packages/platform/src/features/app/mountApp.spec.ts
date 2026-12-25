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
    routes: [{ path: '/', component: Page }],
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
