// @vitest-environment jsdom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { publicPostApi } from '../api/publicPostApi'
import PublicPostDetailView from './PublicPostDetailView.vue'

vi.mock('../api/publicPostApi', () => ({
  publicPostApi: {
    list: vi.fn(),
    getBySlug: vi.fn(),
    getRelated: vi.fn(),
  },
}))

describe('PublicPostDetailView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('replaces URL on 301 canonical slug, calls getRelated with canonical slug, and sanitizes HTML', async () => {
    vi.mocked(publicPostApi.getBySlug).mockResolvedValue({
      id: 'post-1',
      type: 'BERITA',
      title: 'Berita Baru',
      slug: 'new-slug',
      summary: 'Ringkasan',
      body: '<p>Halo</p><script>alert(1)</script><table><tbody><tr><td colspan="2">Ok</td></tr></tbody></table>',
      authorName: 'Redaksi',
      publishedAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
      metaTitle: 'Berita Baru',
      metaDescription: 'Ringkasan',
      tags: [{ id: 't-1', name: 'Madrasah', slug: 'madrasah' }],
    })
    vi.mocked(publicPostApi.getRelated).mockResolvedValue([])

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/news',
          name: 'public-news',
          component: { template: '<div />' },
        },
        {
          path: '/news/:slug',
          name: 'public-news-detail',
          component: PublicPostDetailView,
          meta: { postType: 'BERITA' },
        },
      ],
    })
    await router.push('/news/old-slug')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(PublicPostDetailView, {
      global: {
        plugins: [createPinia(), router, [VueQueryPlugin, { queryClient }]],
      },
    })
    setActivePinia(createPinia())
    await flushPromises()

    expect(publicPostApi.getBySlug).toHaveBeenCalledWith('berita', 'old-slug')
    expect(router.currentRoute.value.fullPath).toBe('/news/new-slug')
    expect(publicPostApi.getRelated).toHaveBeenCalledWith('berita', 'new-slug')
    expect(wrapper.find('script').exists()).toBe(false)
    expect(wrapper.find('td').attributes('colspan')).toBe('2')
    const shared = wrapper.get('a[href^="https://wa.me/"]').attributes('href')
    expect(decodeURIComponent(shared ?? '')).toBe(
      `https://wa.me/?text=Berita Baru\n${window.location.origin}${window.location.pathname}`,
    )
  })
})
