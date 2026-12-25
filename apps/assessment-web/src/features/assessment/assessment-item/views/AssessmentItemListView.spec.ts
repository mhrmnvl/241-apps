// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import AssessmentItemListView from './AssessmentItemListView.vue'

const canMock = vi.fn<(perm: string) => boolean>()
const listSemestersMock = vi.fn()
const listClassroomsMock = vi.fn()
const listSubjectsMock = vi.fn()
const loadAssignmentsMock = vi.fn()
const fetchItemsMock = vi.fn()

vi.mock('vue-router', () => ({
  useRoute: () => ({ meta: { category: 'CLASSWORK' }, query: {} }),
  useRouter: () => ({ push: vi.fn(), replace: vi.fn() }),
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

vi.mock('../api/assessmentItemApi', () => ({
  assessmentItemApi: {
    delete: vi.fn(),
  },
  fetchItemsForAssignments: (...args: unknown[]) => fetchItemsMock(...args),
}))

describe('AssessmentItemListView', () => {
  beforeEach(() => {
    canMock.mockReset()
    listSemestersMock.mockReset()
    listClassroomsMock.mockReset()
    listSubjectsMock.mockReset()
    loadAssignmentsMock.mockReset()
    fetchItemsMock.mockReset()
  })

  it('shows empty assignment state cleanly without 403 when user has no teaching assignments', async () => {
    canMock.mockImplementation(
      (perm) =>
        perm === 'semesters.read' ||
        perm === 'classrooms.read' ||
        perm === 'subjects.read',
    )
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
    listClassroomsMock.mockResolvedValue([])
    listSubjectsMock.mockResolvedValue([])
    loadAssignmentsMock.mockResolvedValue({ rows: [], total: 0 })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(AssessmentItemListView, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()
    expect(wrapper.text()).toContain(
      'Tidak ada jadwal mengajar pada semester yang dipilih.',
    )
    expect(fetchItemsMock).not.toHaveBeenCalled()
  })
})
