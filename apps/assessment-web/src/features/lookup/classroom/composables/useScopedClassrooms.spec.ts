// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { semesterApi } from '@/features/lookup/semester/api/semesterApi'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
} from '@/features/lookup/teaching-assignment'
import { useScopedClassrooms } from './useScopedClassrooms'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

vi.mock('@/features/lookup/semester/api/semesterApi', () => ({
  semesterApi: { listAll: vi.fn() },
}))

describe('useScopedClassrooms', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(semesterApi.listAll).mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 't-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 't-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
      {
        id: 'sem-2',
        academicYearId: 'ay-1',
        typeId: 't-2',
        startDate: '2027-01-01',
        endDate: '2027-06-30',
        isActive: false,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 't-2', code: 'EVEN', name: 'Genap', sequence: 2 },
      },
    ])
  })

  it('resets selectedClassroomId and selectedGradeId when switching to an empty semester', async () => {
    const fetchClassrooms = vi.fn((semesterId: string) =>
      Promise.resolve(
        semesterId === 'sem-1'
          ? [
              {
                id: 'cls-7a',
                code: '7A',
                name: 'Kelas 7A',
                gradeId: 'grd-7',
                gradeName: 'VII',
                gradeLevel: 7,
              },
            ]
          : [],
      ),
    )

    let exposed: ReturnType<typeof useScopedClassrooms> | null = null
    const Host = defineComponent({
      setup() {
        exposed = useScopedClassrooms('test-scope', fetchClassrooms, {
          autoSelectSingle: true,
        })
        return () => h('div')
      },
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(exposed!.selectedClassroomId.value).toBe('cls-7a')
    expect(exposed!.selectedGradeId.value).toBe('grd-7')

    exposed!.selectedSemesterId.value = 'sem-2'
    await flushPromises()

    expect(exposed!.selectedClassroomId.value).toBe(EVERY_CLASSROOM)
    expect(exposed!.selectedGradeId.value).toBe(EVERY_GRADE)
  })
})
