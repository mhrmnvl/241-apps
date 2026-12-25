// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest'
import { computed, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { teachingAssignmentApi } from '@/features/lookup/teaching-assignment'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({ hasPermission: () => true }),
}))

vi.mock('@/features/lookup/semester', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useSemestersQuery: () => ({
    data: computed(() => [
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 't-1',
        type: { id: 't-1', code: 'ODD', name: 'Ganjil' },
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
      },
    ]),
    isPending: computed(() => false),
    isLoadingError: computed(() => false),
    isFetching: computed(() => false),
    refetch: vi.fn(),
  }),
}))

import TeachingDirectoryView from './TeachingDirectoryView.vue'

afterEach(() => {
  vi.restoreAllMocks()
})

function mountDirectory() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/teaching', component: TeachingDirectoryView },
      { path: '/teaching/:id', component: { template: '<div />' } },
    ],
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(
    {
      render: () => h(TooltipProvider, null, () => h(TeachingDirectoryView)),
    },
    {
      global: {
        plugins: [createPinia(), router, [VueQueryPlugin, { queryClient }]],
      },
    },
  )
}

describe('TeachingDirectoryView', () => {
  it('loads assignments for active semester and filters by grade and classroom', async () => {
    const listAll = vi
      .spyOn(teachingAssignmentApi, 'listAll')
      .mockResolvedValue([
        {
          id: 'ta-1',
          classroomId: 'cls-7a',
          subjectId: 'sub-1',
          semesterId: 'sem-1',
          employeeId: 'emp-1',
          subject: { id: 'sub-1', name: 'Matematika', code: 'MTK' },
          classroom: {
            id: 'cls-7a',
            code: '7A',
            name: 'Kelas 7A',
            grade: { level: 7, name: 'Kelas 7' },
          },
          employee: { user: { profile: { name: 'Budi Santoso' } } },
        } as never,
      ])

    const wrapper = mountDirectory()
    await flushPromises()

    expect(listAll).toHaveBeenCalledWith({ semesterId: 'sem-1' })
    expect(wrapper.text()).toContain(
      'Pilih tingkat dan kelas untuk menampilkan daftar kelas mengajar.',
    )

    const filters = wrapper.findComponent({ name: 'TeachingDirectoryFilters' })
    filters.vm.$emit('update:grade', '7')
    await flushPromises()
    filters.vm.$emit('update:classroom', 'cls-7a')
    await flushPromises()

    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).toContain('Budi Santoso')
  })
  it('says that the list could not be loaded instead of showing an empty list', async () => {
    vi.spyOn(teachingAssignmentApi, 'listAll').mockRejectedValue(
      new Error('down'),
    )

    const wrapper = mountDirectory()
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain('belum bisa dimuat')
    expect(wrapper.text()).not.toContain('Pilih tingkat dan kelas')
  })
})
