// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { makeTestUser } from '@/__tests__/fixtures'
import { postApi } from '../api/postApi'
import PostListView from './PostListView.vue'

vi.mock('../api/postApi', () => ({
  postApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    archive: vi.fn(),
    pin: vi.fn(),
    remove: vi.fn(),
    restore: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

describe('PostListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(postApi.list).mockResolvedValue({
      data: [
        {
          id: 'post-1',
          type: 'BERITA',
          title: 'Juara Olimpiade',
          slug: 'juara-olimpiade',
          status: 'PUBLISHED',
          authorName: 'Redaksi',
          updatedAt: '2026-12-12T00:00:00Z',
          publishedAt: '2026-12-12T00:00:00Z',
          version: 3,
        },
      ],
      meta: { total: 1, page: 1, limit: 10 },
    })
  })

  it('renders posts list and toggles includeDeleted trash query', async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/admin/news',
          name: 'admin-news',
          component: PostListView,
          meta: { postType: 'BERITA' },
        },
        {
          path: '/admin/content/new/:type',
          name: 'admin-post-new',
          component: { template: '<div />' },
        },
        {
          path: '/admin/content/:id',
          name: 'admin-post-edit',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/admin/news')
    await router.isReady()

    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(
      makeTestUser([
        'portal-posts.read',
        'portal-posts.create',
        'portal-posts.update',
        'portal-posts.publish',
        'portal-posts.delete',
      ]),
    )
    const queryClient = new QueryClient({
      defaultOptions: {
        queries: { retry: false },
        mutations: { retry: false },
      },
    })

    const Host = defineComponent({
      render: () => h(TooltipProvider, null, () => h(PostListView)),
    })

    const wrapper = mount(Host, {
      global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Juara Olimpiade')
    expect(postApi.list).toHaveBeenCalledWith(
      expect.objectContaining({ type: 'BERITA', includeDeleted: false }),
    )

    const trashBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Tempat sampah'))
    await trashBtn?.trigger('click')
    await flushPromises()

    expect(postApi.list).toHaveBeenLastCalledWith(
      expect.objectContaining({ type: 'BERITA', includeDeleted: true }),
    )
  })
})
