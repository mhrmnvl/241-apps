// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import type { App } from 'vue'
import type { RouteMeta } from 'vue-router'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '../auth'
import { notFoundRoute, provideAppShell } from './index'
import NotFoundPage from './NotFoundPage.vue'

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

async function mountPage(
  signedIn: boolean,
  meta: RouteMeta = notFoundRoute.meta,
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  if (signedIn)
    useAuthStore().setUser({
      id: 'u1',
      username: 'admin',
      isActive: true,
      roles: ['ADMIN'],
      permissions: [],
    })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ ...notFoundRoute, meta }],
  })
  await router.push('/tidak-ada')
  const wrapper = mount(NotFoundPage, {
    global: {
      plugins: [
        pinia,
        router,
        {
          install: (app: App) =>
            provideAppShell(app, { name: 'x', menuSections: [] }),
        },
      ],
    },
  })
  await flushPromises()
  return wrapper
}

describe('NotFoundPage', () => {
  beforeEach(() => {
    document.body.innerHTML = ''
  })

  it('is registered as the lazy catch-all route', async () => {
    expect(notFoundRoute).toMatchObject({
      path: '/:pathMatch(.*)*',
      name: 'not-found',
      meta: { title: 'Halaman Tidak Ditemukan' },
    })
    const load = notFoundRoute.component as () => Promise<{ default: object }>
    expect((await load()).default).toBe(NotFoundPage)
  })

  it('renders inside the shell with a user', async () => {
    const wrapper = await mountPage(true)
    expect(wrapper.find('[data-app-scroll]').exists()).toBe(true)
    expect(wrapper.text()).toContain('404 Tidak Ditemukan')
  })

  it('renders alone without a user', async () => {
    const wrapper = await mountPage(false)
    expect(wrapper.find('[data-app-scroll]').exists()).toBe(false)
    expect(wrapper.text()).toContain('404')
  })

  it('takes breadcrumbs from the route when given', async () => {
    const wrapper = await mountPage(true, {
      breadcrumbs: [{ title: 'Beranda', href: '/' }, { title: 'Hilang' }],
    })
    expect(wrapper.find('header').text()).toContain('Hilang')
    expect(wrapper.find('header').text()).not.toContain('Error')
  })
})
