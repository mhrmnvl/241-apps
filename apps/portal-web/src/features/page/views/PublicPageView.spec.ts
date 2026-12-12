// @vitest-environment jsdom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { pageApi } from '../api/pageApi'
import PublicPageView from './PublicPageView.vue'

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

describe('PublicPageView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('canonicalizes 301 redirected slug via router.replace and renders sanitized HTML', async () => {
    vi.mocked(pageApi.getPublic).mockResolvedValue({
      id: 'pg-1',
      title: 'Sejarah Madrasah',
      slug: 'sejarah-madrasah',
      body: '<p>Konten resmi</p><script>alert(1)</script>',
      metaTitle: 'Sejarah Madrasah',
      metaDescription: 'Konten resmi',
      publishedAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    })

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/:pageSlug',
          name: 'public-page',
          component: PublicPageView,
        },
      ],
    })
    await router.push('/sejarah-lama')
    await router.isReady()

    const pinia = createPinia()
    setActivePinia(pinia)
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(PublicPageView, {
      global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(pageApi.getPublic).toHaveBeenCalledWith('sejarah-lama')
    expect(router.currentRoute.value.fullPath).toBe('/sejarah-madrasah')
    expect(wrapper.text()).toContain('Sejarah Madrasah')
    expect(wrapper.find('script').exists()).toBe(false)
  })

  it('renders NotFoundView on 404', async () => {
    vi.mocked(pageApi.getPublic).mockRejectedValue(
      new ServiceRequestError(404, { message: 'Not found' }),
    )

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/:pageSlug',
          name: 'public-page',
          component: PublicPageView,
        },
      ],
    })
    await router.push('/tidak-ada')
    await router.isReady()

    const pinia = createPinia()
    setActivePinia(pinia)
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(PublicPageView, {
      global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('404')
  })
})
