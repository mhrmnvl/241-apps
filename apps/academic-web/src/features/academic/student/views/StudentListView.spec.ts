// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ImportExportDialog } from '@mts241alikhlash/platform/import-export'

const api = vi.hoisted(() => ({ list: vi.fn(), exportStudents: vi.fn() }))

vi.mock('../api/studentApi', () => ({ studentApi: api }))
vi.mock('@/features/academic/grade', () => ({
  gradeApi: { list: () => Promise.resolve([]) },
}))
vi.mock('@/features/academic/classroom', () => ({
  classroomApi: { list: () => Promise.resolve([]) },
}))
vi.mock('@mts241alikhlash/web-shared/utils/download', () => ({
  downloadBlob: vi.fn(),
}))

import StudentFilters from '../components/StudentFilters.vue'
import StudentListView from './StudentListView.vue'

it('limits the list and the export to the chosen grade', async () => {
  api.list.mockResolvedValue({
    data: [],
    meta: { total: 0, page: 1, limit: 20 },
  })
  api.exportStudents.mockResolvedValue(new Blob())
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: StudentListView }],
  })
  await router.push('/?page=2&classroomId=c1')
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'tu',
    isActive: true,
    name: 'Tata Usaha',
    roles: [],
    permissions: [
      'students.read',
      'students.create',
      'students.update',
      'classrooms.read',
    ],
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(StudentListView, {
    global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()

  wrapper.findComponent(StudentFilters).vm.$emit('update:gradeId', 'g7')
  await flushPromises()
  expect(api.list).toHaveBeenLastCalledWith(
    expect.objectContaining({
      gradeId: 'g7',
      classroomId: undefined,
      page: 1,
    }),
  )

  wrapper.getComponent(ImportExportDialog).vm.$emit('export-data')
  await flushPromises()
  expect(api.exportStudents).toHaveBeenCalledWith(
    expect.objectContaining({ gradeId: 'g7' }),
  )
})
