// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { Users } from '@lucide/vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { useAuthStore } from '../auth'
import AppLayout from './AppLayout.vue'

vi.mock('../auth/services/authService', () => ({
  authService: {
    logoutUser: vi.fn(),
    syncAuthenticatedUserProfile: vi.fn().mockResolvedValue(undefined),
  },
}))

const sections: MenuSection[] = [
  {
    label: 'Menu',
    items: [
      { title: 'Terlihat', url: '/a', icon: Users },
      {
        title: 'Tersembunyi',
        url: '/b',
        icon: Users,
        requiredPermission: 'hidden.read',
      },
    ],
  },
]

async function mountLayout(
  props: Record<string, unknown> = {},
  roleNames?: string[],
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'admin',
    isActive: true,
    roles: ['HEAD_OF_ADMINISTRATION'],
    roleNames,
    permissions: ['hidden.read'],
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/')
  const wrapper = mount(AppLayout, {
    props: { menuSections: sections, ...props },
    global: {
      plugins: [pinia, router],
    },
    attachTo: document.body,
  })
  await flushPromises()
  return wrapper
}

describe('AppLayout', () => {
  beforeEach(() => {
    document.body.innerHTML = ''
  })

  it('renders a floating sidebar that collapses to icons', async () => {
    const wrapper = await mountLayout()
    const sidebar = wrapper.get('[data-slot="sidebar"][data-variant]')
    expect(sidebar.attributes('data-variant')).toBe('floating')
    await wrapper.get('[data-slot="sidebar-toggle"]').trigger('click')
    await flushPromises()
    expect(
      wrapper
        .get('[data-slot="sidebar"][data-variant]')
        .attributes('data-collapsible'),
    ).toBe('icon')
  })

  it.each([
    ['the names of the roles', ['Pegawai', 'Kepala TU'], 'Pegawai, Kepala TU'],
    ['no code when the names are not known yet', undefined, 'Akun'],
  ])('shows %s in the account menu', async (_, roleNames, shown) => {
    const wrapper = await mountLayout({}, roleNames)
    await wrapper
      .get('[data-app-topbar] [aria-haspopup=menu]')
      .trigger('keydown', { key: 'Enter' })
    await flushPromises()

    const menu = document.querySelector('[role=menu]')
    expect(menu?.textContent).toContain(shown)
    expect(menu?.textContent).toContain('Keluar')
    expect(menu?.textContent).not.toContain('HEAD_OF_ADMINISTRATION')
    wrapper.unmount()
  })

  it('applies permissionsFor to the menu', async () => {
    const wrapper = await mountLayout({
      permissionsFor: (codes: string[]) =>
        codes.filter((c) => c !== 'hidden.read'),
    })
    expect(wrapper.text()).toContain('Terlihat')
    expect(wrapper.text()).not.toContain('Tersembunyi')
  })

  it('leaves a page the user may not open out of the search', async () => {
    const wrapper = await mountLayout({ permissionsFor: () => [] })
    await wrapper.get('button[aria-label="Cari halaman"]').trigger('click')
    await flushPromises()
    const found = document.body.querySelector('[role="dialog"]')?.textContent
    expect(found).toContain('Terlihat')
    expect(found).not.toContain('Tersembunyi')
  })

  it('shows the item when permissionsFor is not given', async () => {
    const wrapper = await mountLayout()
    expect(wrapper.text()).toContain('Tersembunyi')
  })

  it('gives the content inset the full viewport height', async () => {
    const wrapper = await mountLayout()
    expect(wrapper.get('[data-slot="sidebar-inset"]').classes()).toContain(
      'h-svh',
    )
    expect(wrapper.html()).not.toContain('100svh-3rem')
  })

  it('flattens 3-level nested menus in command search without # placeholders', async () => {
    const nested: MenuSection[] = [
      {
        label: 'Tugas Tambahan',
        items: [
          {
            title: 'Kokurikuler',
            url: '#',
            icon: Users,
            items: [
              {
                title: 'Tingkat 7',
                url: '#',
                items: [{ title: 'Kelas 7A', url: '/cocurricular/7a' }],
              },
            ],
          },
        ],
      },
    ]
    const wrapper = await mountLayout({ menuSections: nested })
    await wrapper.get('button[aria-label="Cari halaman"]').trigger('click')
    await flushPromises()
    const bodyText = document.body.textContent ?? ''
    expect(bodyText).toContain('Tingkat 7 · Kelas 7A')
    expect(document.body.innerHTML).not.toContain('value="Tingkat 7"')
  })
})
