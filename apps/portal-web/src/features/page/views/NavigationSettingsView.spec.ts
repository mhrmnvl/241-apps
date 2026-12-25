// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { makeTestUser } from '@/__tests__/fixtures'
import { pageApi } from '../api/pageApi'
import NavigationSettingsView from './NavigationSettingsView.vue'

vi.mock('../api/pageApi', () => ({
  pageApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    remove: vi.fn(),
    getPublic: vi.fn(),
    listNavigation: vi.fn(),
    listPublicNavigation: vi.fn(),
    createNavItem: vi.fn(),
    updateNavItem: vi.fn(),
    reorderNavItems: vi.fn(),
    removeNavItem: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

describe('NavigationSettingsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(pageApi.list).mockResolvedValue([
      {
        id: 'pg-pub',
        authorId: 'u-1',
        title: 'Profil',
        slug: 'profil',
        body: '<p>Profil</p>',
        status: 'PUBLISHED',
        publishedAt: '2026-12-12T00:00:00Z',
        version: 1,
        createdAt: '2026-12-12T00:00:00Z',
        updatedAt: '2026-12-12T00:00:00Z',
      },
      {
        id: 'pg-draft',
        authorId: 'u-1',
        title: 'Draf Tersembunyi',
        slug: 'draf',
        body: '<p>Draf</p>',
        status: 'DRAFT',
        version: 1,
        createdAt: '2026-12-12T00:00:00Z',
        updatedAt: '2026-12-12T00:00:00Z',
      },
    ])
    vi.mocked(pageApi.listNavigation).mockResolvedValue([
      {
        id: 'nav-1',
        label: 'Berita',
        routeKey: 'berita',
        pageId: null,
        externalUrl: null,
        displayOrder: 0,
        isActive: true,
      },
      {
        id: 'nav-2',
        label: 'Profil',
        routeKey: null,
        pageId: 'pg-pub',
        externalUrl: null,
        displayOrder: 1,
        isActive: true,
      },
    ])
  })

  it('reorders items optimistically and rolls back when PATCH /portal/navigation/order fails', async () => {
    vi.mocked(pageApi.reorderNavItems).mockRejectedValueOnce(new Error('fail'))

    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(
      makeTestUser(['portal-pages.read', 'portal-pages.update']),
    )
    const queryClient = new QueryClient({
      defaultOptions: {
        queries: { retry: false },
        mutations: { retry: false },
      },
    })

    const Host = defineComponent({
      render: () => h(TooltipProvider, null, () => h(NavigationSettingsView)),
    })

    const wrapper = mount(Host, {
      global: { plugins: [pinia, [VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    const labelsBefore = wrapper
      .findAll('[data-testid="nav-item-label"]')
      .map((el) => el.text())
    expect(labelsBefore).toEqual(['Berita', 'Profil'])

    await wrapper.find('[data-testid="nav-move-down-nav-1"]').trigger('click')
    await flushPromises()

    expect(pageApi.reorderNavItems).toHaveBeenCalledWith(['nav-2', 'nav-1'])
    const labelsAfterRollback = wrapper
      .findAll('[data-testid="nav-item-label"]')
      .map((el) => el.text())
    expect(labelsAfterRollback).toEqual(['Berita', 'Profil'])
  })

  it('hides the menu editor when the menu failed to load', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(makeTestUser(['portal-pages.update']))
    vi.mocked(pageApi.listNavigation).mockRejectedValue(new Error('offline'))
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(NavigationSettingsView, {
      global: { plugins: [pinia, [VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Menu portal belum bisa dimuat')
    expect(wrapper.find('form').exists()).toBe(false)
  })
})
