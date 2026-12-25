// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { SearchInput } from '@mts241alikhlash/ui'

const api = vi.hoisted(() => ({ listPage: vi.fn(), listMinePage: vi.fn() }))

vi.mock('../api/teachingAssignmentApi', () => ({ teachingAssignmentApi: api }))

import TeachingAssignmentView from './TeachingAssignmentView.vue'

const emptyPage = { data: [], meta: { total: 0, page: 1, limit: 20 } }

async function mountView(permissions: string[], path = '/') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: TeachingAssignmentView }],
  })
  await router.push(path)
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'kurikulum',
    isActive: true,
    name: 'Kurikulum',
    roles: [],
    permissions,
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(TeachingAssignmentView, {
    global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return { wrapper, router }
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  api.listPage.mockResolvedValue(emptyPage)
  api.listMinePage.mockResolvedValue({
    data: [],
    meta: { total: 0, page: 1, limit: 20 },
  })
})

afterEach(() => {
  vi.useRealTimers()
  vi.clearAllMocks()
})

describe('TeachingAssignmentView', () => {
  it('asks the server for the teacher and starts again at page one', async () => {
    const { wrapper } = await mountView(
      ['teaching-assignments.read', 'teaching-assignments.read-own'],
      '/?page=3',
    )
    api.listPage.mockClear()
    api.listMinePage.mockClear()

    wrapper.findComponent(SearchInput).vm.$emit('update:modelValue', 'siti ')
    await vi.advanceTimersByTimeAsync(500)
    await flushPromises()

    expect(api.listPage).toHaveBeenLastCalledWith(
      expect.objectContaining({ search: 'siti', page: 1 }),
    )
    expect(api.listMinePage).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Tidak ada penugasan untuk guru')
  })

  it('has no teacher search for a teacher who sees only the own list', async () => {
    const { wrapper } = await mountView(
      ['teaching-assignments.read-own'],
      '/?search=siti',
    )
    expect(wrapper.findComponent(SearchInput).exists()).toBe(false)
    expect(api.listMinePage).toHaveBeenCalledOnce()
    expect(api.listPage).not.toHaveBeenCalled()
  })
})
