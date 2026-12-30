// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { taxonomyApi } from '@/features/taxonomy/api/taxonomyApi'
import { buttonNamed } from '@/test/buttonNamed'
import { publicPostApi } from '../api/publicPostApi'
import PublicPostListView from './PublicPostListView.vue'

afterEach(() => vi.restoreAllMocks())

it('marks the chosen category as pressed', async () => {
  vi.spyOn(taxonomyApi, 'listPublicCategories').mockResolvedValue([])
  vi.spyOn(publicPostApi, 'list').mockResolvedValue({
    data: [],
    meta: { page: 1, limit: 12, total: 0 },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/news',
        component: PublicPostListView,
        meta: { postType: 'BERITA' },
      },
    ],
  })
  await router.push('/news')
  const wrapper = mount(PublicPostListView, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
  await flushPromises()

  const all = () => buttonNamed(wrapper, 'Semua').attributes('aria-pressed')
  expect(all()).toBe('true')
  await router.push('/news?categorySlug=prestasi')
  await flushPromises()
  expect(all()).toBe('false')
})
