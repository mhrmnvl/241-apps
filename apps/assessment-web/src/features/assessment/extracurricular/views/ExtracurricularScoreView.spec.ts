// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { semesterApi } from '@/features/lookup/semester/api/semesterApi'
import { extracurricularApi } from '../api/extracurricularApi'
import ExtracurricularScoreView from './ExtracurricularScoreView.vue'

const granted = new Set<string>()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...perms: string[]) => perms.some((perm) => granted.has(perm)),
  }),
  useAuthSession: () => ({
    hasPermission: (perm: string) => granted.has(perm),
  }),
}))

vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: vi.fn(),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}))

vi.mock('@/features/lookup/semester/api/semesterApi', () => ({
  semesterApi: { listAll: vi.fn() },
}))

vi.mock('../api/extracurricularApi', () => ({
  extracurricularApi: {
    list: vi.fn(),
    scores: vi.fn(),
    save: vi.fn(),
    members: vi.fn(),
    saveMembers: vi.fn(),
  },
}))

const mockedSemesters = vi.mocked(semesterApi.listAll)
const mockedList = vi.mocked(extracurricularApi.list)
const mockedScores = vi.mocked(extracurricularApi.scores)

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(ExtracurricularScoreView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        DialogPortal: { template: '<div><slot /></div>' },
      },
    },
  })
}

describe('ExtracurricularScoreView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    granted.clear()
    granted.add('extracurricular-scores.read')
    granted.add('semesters.read')
    mockedSemesters.mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 'st-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 'st-1', name: 'Ganjil', sequence: 1 },
      },
    ])
    mockedList.mockResolvedValue([
      {
        id: 'ek-1',
        name: 'Pramuka',
        memberCount: 1,
        scoredCount: 1,
        canManage: true,
      },
    ])
    mockedScores.mockResolvedValue([
      {
        enrollmentId: 'enr-1',
        studentName: 'Ahmad Fauzi',
        studentNis: '241001',
        studentNisn: '0012345678',
        studentGender: 'MALE',
        classroomCode: '7A',
        gradeName: 'Kelas 7',
        grade: 'A',
        description: 'Aktif',
      },
    ])
  })

  it('hides Kelola Anggota button when canManage is true but member-management permissions are absent', async () => {
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Ahmad Fauzi')
    expect(wrapper.text()).not.toContain('Kelola Anggota')
  })

  it('shows Kelola Anggota button when canManage and extracurricular-members.manage are granted', async () => {
    granted.add('extracurricular-members.manage')
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Kelola Anggota')
  })
})
