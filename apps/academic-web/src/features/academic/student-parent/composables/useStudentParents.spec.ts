// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'

const mocks = vi.hoisted(() => ({
  listRelations: vi.fn().mockResolvedValue({ data: [], meta: { total: 0 } }),
  listStudents: vi.fn().mockResolvedValue([]),
  listParents: vi.fn().mockResolvedValue([]),
}))

vi.mock('../api/studentParentApi', () => ({
  studentParentApi: {
    list: mocks.listRelations,
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
  },
}))

vi.mock('@/features/academic/shared/roster/rosterApi', () => ({
  studentRosterApi: { list: mocks.listStudents },
}))

vi.mock('@/features/academic/parent', () => ({
  parentApi: { listAll: mocks.listParents },
}))

import { useStudentParents } from './useStudentParents'

afterEach(() => {
  vi.clearAllMocks()
})

describe('useStudentParents permission gating', () => {
  it('does not call /student-parents or stay loading when students.read is missing', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const auth = useAuthStore()
    auth.setUser({
      id: 'u-1',
      identifier: 'updater',
      isActive: true,
      name: 'Staf',
      roles: [],
      permissions: ['students.update'],
    })

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/', component: { template: '<div />' } }],
    })
    await router.push('/')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const Harness = defineComponent({
      setup() {
        const state = useStudentParents()
        return { state }
      },
      template: '<div>{{ state.isLoading.value }}</div>',
    })

    const wrapper = mount(Harness, {
      global: {
        plugins: [pinia, router, [VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(mocks.listRelations).not.toHaveBeenCalled()
    expect(mocks.listStudents).not.toHaveBeenCalled()
    expect(mocks.listParents).not.toHaveBeenCalled()
    expect(wrapper.text()).toBe('false')
  })
})
