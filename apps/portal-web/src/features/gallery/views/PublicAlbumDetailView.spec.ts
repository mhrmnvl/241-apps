// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { DOMWrapper, flushPromises, mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { galleryApi } from '../api/galleryApi'
import PublicAlbumDetailView from './PublicAlbumDetailView.vue'

vi.mock('../api/galleryApi', () => ({
  galleryApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    addPhoto: vi.fn(),
    updatePhoto: vi.fn(),
    reorderPhotos: vi.fn(),
    removePhoto: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    remove: vi.fn(),
    listPublic: vi.fn(),
    getPublicBySlug: vi.fn(),
  },
}))

describe('PublicAlbumDetailView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('formats YYYY-MM-DD in UTC, loads page 2 without meta.totalPages, and navigates lightbox with keyboard', async () => {
    vi.mocked(galleryApi.getPublicBySlug)
      .mockResolvedValueOnce({
        id: 'alb-1',
        title: 'Peringatan 17 Agustus',
        slug: 'peringatan-17-agustus',
        description: 'Lomba dan upacara',
        eventDate: '2026-08-17',
        photoCount: 3,
        publishedAt: '2026-08-18T00:00:00Z',
        photos: {
          data: [
            {
              id: 'p1',
              imageUrl: '/portal/public/media/f1',
              altText: 'Foto Pertama',
              caption: 'Baris berbaris',
              displayOrder: 0,
            },
            {
              id: 'p2',
              imageUrl: '/portal/public/media/f2',
              altText: 'Foto Kedua',
              caption: null,
              displayOrder: 1,
            },
          ],
          meta: { total: 3, page: 1, limit: 2 },
        },
      })
      .mockResolvedValueOnce({
        id: 'alb-1',
        title: 'Peringatan 17 Agustus',
        slug: 'peringatan-17-agustus',
        description: 'Lomba dan upacara',
        eventDate: '2026-08-17',
        photoCount: 3,
        publishedAt: '2026-08-18T00:00:00Z',
        photos: {
          data: [
            {
              id: 'p3',
              imageUrl: '/portal/public/media/f3',
              altText: 'Foto Ketiga',
              caption: 'Penutupan',
              displayOrder: 2,
            },
          ],
          meta: { total: 3, page: 2, limit: 2 },
        },
      })

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/gallery/:slug',
          name: 'public-gallery-detail',
          component: PublicAlbumDetailView,
        },
      ],
    })
    await router.push('/gallery/peringatan-17-agustus')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(PublicAlbumDetailView, {
      global: {
        plugins: [createPinia(), router, [VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('17 Agustus 2026')
    expect(wrapper.findAll('button[aria-label^="Buka foto:"]')).toHaveLength(2)

    const loadMoreBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Muat lebih banyak'))
    expect(loadMoreBtn).toBeDefined()
    await loadMoreBtn?.trigger('click')
    await flushPromises()

    expect(galleryApi.getPublicBySlug).toHaveBeenLastCalledWith(
      'peringatan-17-agustus',
      2,
    )
    expect(wrapper.findAll('button[aria-label^="Buka foto:"]')).toHaveLength(3)
    expect(
      wrapper
        .findAll('button')
        .find((b) => b.text().includes('Muat lebih banyak')),
    ).toBeUndefined()

    const page = new DOMWrapper(document.body)
    const press = async (key: string) => {
      await page.get('[role="dialog"]').trigger('keydown', { key })
      await flushPromises()
    }
    await wrapper
      .get('button[aria-label="Buka foto: Foto Pertama"]')
      .trigger('click')
    await flushPromises()
    expect(page.get('[role="dialog"] h2').text()).toBe('Foto 1 dari 3')
    await press('ArrowLeft')
    expect(page.get('[role="dialog"] h2').text()).toBe('Foto 1 dari 3')
    await press('ArrowRight')
    expect(page.get('[role="dialog"] h2').text()).toBe('Foto 2 dari 3')
    await press('ArrowLeft')
    expect(page.get('[role="dialog"] h2').text()).toBe('Foto 1 dari 3')
    await press('Escape')
    expect(page.find('[role="dialog"]').exists()).toBe(false)

    wrapper.unmount()
  })
})
