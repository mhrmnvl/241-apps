// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { Users } from '@lucide/vue'
import { computed, defineComponent, h, ref } from 'vue'
import type { App } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { configureAuth, useAuthStore } from '../auth'
import AppShellLayout from './AppShellLayout.vue'
import { provideAppShell } from './index'
import type { AppShellConfig } from './index'

const { sso } = vi.hoisted(() => ({
  sso: { list: [] as { key: string; label: string; url: string }[] },
}))

vi.mock('../auth/composables/useSsoApps', () => ({
  useSsoApps: () => ({
    apps: { value: sso.list },
    load: vi.fn().mockResolvedValue(undefined),
  }),
}))

vi.mock('../auth/services/authService', () => ({
  authService: {
    logoutUser: vi.fn(),
    syncAuthenticatedUserProfile: vi.fn().mockResolvedValue(undefined),
  },
}))

function section(title: string): MenuSection {
  return { label: 'Menu', items: [{ title, url: '/a', icon: Users }] }
}

async function mountShell(
  config: AppShellConfig | null,
  slots: Record<string, string> = {},
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'admin',
    isActive: true,
    roles: ['ADMIN'],
    permissions: ['hidden.read'],
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/')
  const shell = {
    install: (app: App) => {
      if (config) provideAppShell(app, config)
    },
  }
  const wrapper = mount(AppShellLayout, {
    slots,
    global: { plugins: [pinia, router, shell] },
    attachTo: document.body,
  })
  await flushPromises()
  return wrapper
}

describe('AppShellLayout', () => {
  beforeEach(() => {
    document.body.innerHTML = ''
    sso.list = []
    configureAuth({ ssoApp: 'employee' })
  })

  it('renders menu sections from an array and the fallback switcher name', async () => {
    const wrapper = await mountShell({
      name: '241 Kepegawaian',
      menuSections: [section('Pegawai')],
    })
    expect(wrapper.text()).toContain('Pegawai')
    expect(wrapper.text()).toContain('241 Kepegawaian')
    expect(wrapper.get('img').attributes('src')).toBe('/logo.webp')
  })

  it('shows the app logo for the current app', async () => {
    const wrapper = await mountShell({
      name: 'Istiqra',
      logo: '/istiqra.webp',
      menuSections: [],
    })
    expect(wrapper.get('img').attributes('src')).toBe('/istiqra.webp')
  })

  it('updates the sidebar when a menu composable changes', async () => {
    const title = ref('Kelas 7A')
    const wrapper = await mountShell({
      name: 'x',
      menuSections: () => computed(() => [section(title.value)]),
    })
    expect(wrapper.text()).toContain('Kelas 7A')
    title.value = 'Kelas 8B'
    await flushPromises()
    expect(wrapper.text()).toContain('Kelas 8B')
    expect(wrapper.text()).not.toContain('Kelas 7A')
  })

  it('passes permissionsFor to the menu', async () => {
    const wrapper = await mountShell({
      name: 'x',
      menuSections: [
        {
          label: 'Menu',
          items: [
            {
              title: 'Tersembunyi',
              url: '/b',
              icon: Users,
              requiredPermission: 'hidden.read',
            },
          ],
        },
      ],
      permissionsFor: () => [],
    })
    expect(wrapper.text()).not.toContain('Tersembunyi')
  })

  it('renders default and breadcrumb slots', async () => {
    const wrapper = await mountShell(
      { name: 'x', menuSections: [] },
      { default: '<p>Isi halaman</p>', breadcrumb: '<p>Remah khusus</p>' },
    )
    expect(wrapper.text()).toContain('Isi halaman')
    expect(wrapper.text()).toContain('Remah khusus')
  })

  it('fails loudly without provideAppShell', async () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    await expect(mountShell(null)).rejects.toThrow(
      'provideAppShell must be called before mounting the app shell',
    )
    warn.mockRestore()
  })

  it('renders the router view when given no content', async () => {
    const page = defineComponent({ render: () => h('p', 'Dari rute') })
    const pinia = createPinia()
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/', component: page }],
    })
    await router.push('/')
    const wrapper = mount(AppShellLayout, {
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
    expect(wrapper.text()).toContain('Dari rute')
  })
})
