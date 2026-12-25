// @vitest-environment happy-dom
import { h } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import AssessmentWeightListView from './AssessmentWeightListView.vue'

const canMock = vi.fn<(perm: string) => boolean>()
const listSemestersMock = vi.fn()
const listClassroomsMock = vi.fn()
const listSubjectsMock = vi.fn()
const loadAssignmentsMock = vi.fn()
const getWeightsMock = vi.fn()

const routeQuery: Record<string, string> = {}

vi.mock('vue-router', () => ({
  useRoute: () => ({ query: routeQuery }),
  useRouter: () => ({ push: vi.fn(), replace: vi.fn() }),
}))

vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: () => ({
    setBreadcrumbs: vi.fn(),
    resetBreadcrumbs: vi.fn(),
  }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: canMock }),
  useAuthSession: () => ({ hasPermission: canMock }),
}))

vi.mock('@/features/lookup/semester/api/semesterApi', () => ({
  semesterApi: { listAll: () => listSemestersMock() },
}))

vi.mock('@/features/lookup/classroom/api/classroomApi', () => ({
  classroomApi: { listAll: () => listClassroomsMock() },
}))

vi.mock('@/features/lookup/subject/api/subjectApi', () => ({
  subjectApi: { listAll: () => listSubjectsMock() },
}))

vi.mock('@/features/lookup/teaching-assignment/loadAssignments', () => ({
  loadAssignments: (...args: unknown[]) => loadAssignmentsMock(...args),
}))

vi.mock('../api/assessmentWeightApi', () => ({
  assessmentWeightApi: { getWeights: () => getWeightsMock() },
}))

describe('AssessmentWeightListView', () => {
  beforeEach(() => {
    for (const key of Object.keys(routeQuery)) delete routeQuery[key]
    canMock.mockReset()
    listSemestersMock.mockReset()
    listClassroomsMock.mockReset()
    listSubjectsMock.mockReset()
    loadAssignmentsMock.mockReset()
    getWeightsMock.mockReset().mockResolvedValue([])
  })

  it('groups teaching assignments by subject at top drill-down level', async () => {
    canMock.mockReturnValue(true)
    listSemestersMock.mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 't-1',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 't-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
    ])
    listClassroomsMock.mockResolvedValue([
      {
        id: 'c-1',
        code: '7A',
        name: 'Kelas 7A',
        gradeId: 'g-7',
        grade: { id: 'g-7', level: 7, name: 'VII', isActive: true },
      },
    ])
    listSubjectsMock.mockResolvedValue([
      { id: 'sub-1', name: 'Matematika', code: 'MTK' },
    ])
    loadAssignmentsMock.mockResolvedValue({
      rows: [
        {
          id: 'ta-1',
          classroomId: 'c-1',
          subjectId: 'sub-1',
          semesterId: 'sem-1',
        },
      ],
      total: 1,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(
      {
        render: () =>
          h(TooltipProvider, null, () => h(AssessmentWeightListView)),
      },
      { global: { plugins: [[VueQueryPlugin, { queryClient }]] } },
    )
    await flushPromises()
    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).toContain('Bobot Penilaian')
  })

  it('shows the active grade title when drilling into a non-first grade of a multi-grade subject', async () => {
    canMock.mockReturnValue(true)
    routeQuery.subject = 'sub-1'
    routeQuery.grade = 'g-8'
    listSemestersMock.mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 't-1',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 't-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
    ])
    listClassroomsMock.mockResolvedValue([
      {
        id: 'c-7',
        code: '7A',
        name: 'Kelas 7A',
        gradeId: 'g-7',
        grade: { id: 'g-7', level: 7, name: 'VII', isActive: true },
      },
      {
        id: 'c-8',
        code: '8A',
        name: 'Kelas 8A',
        gradeId: 'g-8',
        grade: { id: 'g-8', level: 8, name: 'VIII', isActive: true },
      },
    ])
    listSubjectsMock.mockResolvedValue([
      { id: 'sub-1', name: 'Matematika', code: 'MTK' },
    ])
    loadAssignmentsMock.mockResolvedValue({
      rows: [
        {
          id: 'ta-7',
          classroomId: 'c-7',
          subjectId: 'sub-1',
          semesterId: 'sem-1',
        },
        {
          id: 'ta-8',
          classroomId: 'c-8',
          subjectId: 'sub-1',
          semesterId: 'sem-1',
        },
      ],
      total: 2,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(
      {
        render: () =>
          h(TooltipProvider, null, () => h(AssessmentWeightListView)),
      },
      { global: { plugins: [[VueQueryPlugin, { queryClient }]] } },
    )
    await flushPromises()
    expect(wrapper.find('[data-slot="card-title"]').text()).toBe('Tingkat VIII')
    expect(wrapper.text()).toContain('Belum Diatur')

    getWeightsMock.mockReset().mockRejectedValue(new Error('down'))
    const failed = mount(
      {
        render: () =>
          h(TooltipProvider, null, () => h(AssessmentWeightListView)),
      },
      { global: { plugins: [[VueQueryPlugin, { queryClient }]] } },
    )
    await flushPromises()
    expect(failed.text()).toContain('8A')
    expect(failed.text()).not.toContain('Belum Diatur')
    expect(getWeightsMock).toHaveBeenCalledTimes(1)
  })
})
