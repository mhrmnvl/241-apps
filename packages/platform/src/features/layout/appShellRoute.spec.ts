// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { defineComponent, h } from 'vue'
import type { App } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { describe, expect, it, vi } from 'vitest'
import { appShellRoute, provideAppShell } from './index'
import AppShellLayout from './AppShellLayout.vue'

vi.mock('../auth/composables/useSsoApps', () => ({
  useSsoApps: () => ({
    apps: { value: [] },
    load: vi.fn().mockResolvedValue(undefined),
  }),
}))

vi.mock('../auth/services/authService', () => ({
  authService: {
    logoutUser: vi.fn(),
    syncAuthenticatedUserProfile: vi.fn().mockResolvedValue(undefined),
  },
}))

const page = (text: string) => defineComponent({ render: () => h('p', text) })

describe('appShellRoute', () => {
  it('wraps children in order under a lazy shell', async () => {
    const children = [
      { path: 'satu', component: page('Satu') },
      { path: 'dua', component: page('Dua') },
    ]
    const route = appShellRoute(children, { requiresAuth: true })
    expect(route.path).toBe('/')
    expect(route.children).toEqual(children)
    expect(route.meta).toEqual({ requiresAuth: true })
    const load = route.component as () => Promise<{ default: object }>
    expect((await load()).default).toBe(AppShellLayout)
  })

  it('renders deep links of two shell records inside the shell', async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        appShellRoute([{ path: 'satu', component: page('Halaman satu') }]),
        appShellRoute([{ path: 'dua', component: page('Halaman dua') }]),
      ],
    })
    const wrapper = mount(
      { render: () => h(RouterView) },
      {
        global: {
          plugins: [
            createPinia(),
            router,
            {
              install: (app: App) =>
                provideAppShell(app, { name: 'x', menuSections: [] }),
            },
          ],
        },
      },
    )
    for (const [path, text] of [
      ['/satu', 'Halaman satu'],
      ['/dua', 'Halaman dua'],
    ] as const) {
      await router.push(path)
      await flushPromises()
      expect(wrapper.find('[data-app-scroll]').text()).toContain(text)
    }
  })
})
