// @vitest-environment happy-dom
import { h, reactive } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { Select } from '@mts241alikhlash/ui/select'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { semesterApi } from '@/features/lookup/semester/api/semesterApi'
import { cocurricularApi } from '../api/cocurricularApi'
import CocurricularView from './CocurricularView.vue'

const granted = new Set<string>(['cocurricular-scores.read', 'semesters.read'])
const routeQuery = reactive<Record<string, string>>({})
const mockPush = vi.fn((loc: { query?: Record<string, string> }) => {
  for (const key of Object.keys(routeQuery)) delete routeQuery[key]
  if (loc.query) Object.assign(routeQuery, loc.query)
})
const mockReplace = vi.fn()

vi.mock('vue-router', () => ({
  useRoute: () => ({ path: '/cocurricular', query: routeQuery }),
  useRouter: () => ({ push: mockPush, replace: mockReplace }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...perms: string[]) => perms.some((perm) => granted.has(perm)),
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

vi.mock('../api/cocurricularApi', () => ({
  cocurricularApi: {
    dimensions: vi.fn(),
    classrooms: vi.fn(),
    detail: vi.fn(),
    createActivity: vi.fn(),
    updateActivity: vi.fn(),
    deleteActivity: vi.fn(),
    saveScores: vi.fn(),
    submitActivity: vi.fn(),
    submitClassroom: vi.fn(),
  },
}))

const mockedSemesters = vi.mocked(semesterApi.listAll)
const mockedDimensions = vi.mocked(cocurricularApi.dimensions)
const mockedClassrooms = vi.mocked(cocurricularApi.classrooms)
const mockedDetail = vi.mocked(cocurricularApi.detail)

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(
    {
      render: () => h(TooltipProvider, null, () => h(CocurricularView)),
    },
    {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
        stubs: {
          DialogPortal: { template: '<div><slot /></div>' },
        },
      },
    },
  )
}

describe('CocurricularView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    for (const key of Object.keys(routeQuery)) delete routeQuery[key]
    mockedSemesters.mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 'st-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 'st-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
    ])
    mockedDimensions.mockResolvedValue([
      { group: 'Panca Cinta', label: 'Keimanan' },
    ])
    mockedClassrooms.mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        gradeId: 'grd-1',
        gradeName: 'Kelas 7',
        gradeLevel: 7,
        activityCount: 1,
        canManage: true,
      },
    ])
    mockedDetail.mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      canManage: true,
      isLocked: false,
      activities: [
        {
          id: 'act-1',
          dimension: 'Keimanan',
          description: 'Pembiasaan shalat dhuha',
          canEdit: true,
          submittedAt: null,
          submissionStatus: 'NOT_SUBMITTED',
        },
      ],
      students: [
        {
          enrollmentId: 'enr-1',
          studentName: 'Ahmad Fauzi',
          studentNis: '241001',
          studentNisn: '0012345678',
          studentGender: 'MALE',
          levels: { 'act-1': 'SB' },
        },
      ],
    })
  })

  it('offers the teacher list only to who manages every classroom', async () => {
    const teachersButton = async () => {
      const wrapper = mountView()
      await flushPromises()
      return wrapper.find('[data-testid="cocurricular-teachers"]').exists()
    }
    expect(await teachersButton()).toBe(false)
    granted.add('cocurricular-scores.manage-all')
    expect(await teachersButton()).toBe(false)
    granted.add('employees.read')
    expect(await teachersButton()).toBe(true)
    granted.delete('cocurricular-scores.manage-all')
    granted.delete('employees.read')
  })

  it('auto-selects single classroom and renders cocurricular activities', async () => {
    const wrapper = mountView()
    await flushPromises()

    expect(mockedClassrooms).toHaveBeenCalledWith('sem-1')
    expect(mockedDetail).toHaveBeenCalledWith('cls-1', 'sem-1')
    expect(wrapper.text()).toContain('Keimanan')
    expect(wrapper.text()).toContain('Pembiasaan shalat dhuha')
    expect(wrapper.text()).toContain('Belum Terkirim')
  })

  it('loads classrooms and detail without semesters.read and resets unsaved draft when switching activity', async () => {
    granted.delete('semesters.read')
    mockedDetail.mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      canManage: true,
      isLocked: false,
      activities: [
        {
          id: 'act-1',
          dimension: 'Keimanan',
          description: 'Kegiatan A',
          canEdit: true,
          submittedAt: null,
          submissionStatus: 'NOT_SUBMITTED',
        },
        {
          id: 'act-2',
          dimension: 'Kemandirian',
          description: 'Kegiatan B',
          canEdit: true,
          submittedAt: null,
          submissionStatus: 'NOT_SUBMITTED',
        },
      ],
      students: [
        {
          enrollmentId: 'enr-1',
          studentName: 'Ahmad Fauzi',
          studentNis: '241001',
          studentNisn: '0012345678',
          studentGender: 'MALE',
          levels: { 'act-1': 'SB' },
        },
      ],
    })
    routeQuery.activity = 'act-1'

    const wrapper = mountView()
    await flushPromises()

    expect(mockedSemesters).not.toHaveBeenCalled()
    expect(mockedDetail).toHaveBeenCalledWith('cls-1', undefined)

    const selects = wrapper.findAllComponents(Select)
    expect(selects.length).toBeGreaterThan(0)
    selects[selects.length - 1].vm.$emit('update:modelValue', 'B')
    await flushPromises()

    const saveBeforeSwitch = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Simpan'))
    expect(saveBeforeSwitch?.attributes('disabled')).toBeUndefined()

    routeQuery.activity = 'act-2'
    await flushPromises()

    const saveAfterSwitch = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Simpan'))
    expect(saveAfterSwitch?.attributes('disabled')).toBeDefined()

    granted.add('semesters.read')
  })
})
