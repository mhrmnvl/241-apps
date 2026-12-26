// @vitest-environment happy-dom
import { h, reactive } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { studentEnrollmentApi } from '@/features/lookup/classroom/api/studentEnrollmentApi'
import { semesterApi } from '@/features/lookup/semester/api/semesterApi'
import { studentApi } from '@/features/lookup/student/api/studentApi'
import { attendanceApi } from '../api/attendanceApi'
import AttendanceInputView from './AttendanceInputView.vue'

const granted = new Set<string>()
const routeQuery = reactive<Record<string, string>>({})
const mockPush = vi.fn()

vi.mock('vue-router', () => ({
  useRoute: () => ({
    path: '/attendance/input',
    query: routeQuery,
  }),
  useRouter: () => ({
    push: mockPush,
  }),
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

vi.mock('@/features/lookup/classroom/api/studentEnrollmentApi', () => ({
  studentEnrollmentApi: { listAll: vi.fn() },
}))

vi.mock('@/features/lookup/student/api/studentApi', () => ({
  studentApi: { count: vi.fn() },
}))

vi.mock('../api/attendanceApi', () => ({
  attendanceApi: {
    listClassrooms: vi.fn(),
    listAttendances: vi.fn(),
    getGateSuggestions: vi.fn(),
    bulkUpsertAttendances: vi.fn(),
  },
}))

const mockedSemesters = vi.mocked(semesterApi.listAll)
const mockedClassrooms = vi.mocked(attendanceApi.listClassrooms)
const mockedEnrollments = vi.mocked(studentEnrollmentApi.listAll)
const mockedAttendances = vi.mocked(attendanceApi.listAttendances)
const mockedSuggestions = vi.mocked(attendanceApi.getGateSuggestions)
const mockedBulkSave = vi.mocked(attendanceApi.bulkUpsertAttendances)

function classroom(id: string, code: string, canManage = true) {
  return {
    id,
    code,
    gradeId: 'grd-1',
    gradeName: 'VII',
    gradeLevel: 7,
    canManage,
  }
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(
    {
      render: () => h(TooltipProvider, null, () => h(AttendanceInputView)),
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

describe('AttendanceInputView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    granted.clear()
    for (const key of Object.keys(routeQuery)) {
      delete routeQuery[key]
    }
    vi.mocked(studentApi.count).mockResolvedValue(0)
  })

  it('shows inline permission alert when semesters.read or enrollments.read is missing', async () => {
    granted.add('attendances.manage')
    routeQuery.grade = 'grd-1'
    routeQuery.classroom = 'cls-1'

    const wrapper = mountView()
    await flushPromises()

    expect(mockedSemesters).not.toHaveBeenCalled()
    expect(mockedEnrollments).not.toHaveBeenCalled()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('enrollments.read')
  })

  it('loads students, resets dirty edits on date switch, and saves bulk attendance', async () => {
    granted.add('attendances.manage')
    granted.add('semesters.read')
    granted.add('enrollments.read')
    routeQuery.grade = 'grd-1'
    routeQuery.classroom = 'cls-1'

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
    mockedClassrooms.mockResolvedValue([classroom('cls-1', '7A')])
    mockedEnrollments.mockResolvedValue([
      {
        id: 'enr-1',
        studentId: 'stu-1',
        classroomId: 'cls-1',
        semesterId: 'sem-1',
        status: 'ACTIVE',
        enrolledAt: '2026-07-01T00:00:00Z',
        student: {
          id: 'stu-1',
          nis: '241001',
          userId: 'u-1',
          user: {
            id: 'u-1',
            username: '241001',
            isActive: true,
            profile: { name: 'Ahmad Fauzi' },
          },
        },
      },
    ])
    mockedAttendances.mockResolvedValue([])
    mockedSuggestions.mockResolvedValue({
      available: true,
      date: '2026-08-10',
      suggestions: [],
      unscannedEnrollmentIds: [],
    })
    mockedBulkSave.mockResolvedValue({ saved: 1 })

    const wrapper = mountView()
    await flushPromises()

    expect(mockedAttendances).toHaveBeenCalledWith(
      expect.objectContaining({ classroomId: 'cls-1', semesterId: 'sem-1' }),
    )
    const noteInput = wrapper.find('input[placeholder="Catatan..."]')
    expect(noteInput.exists()).toBe(true)
    await noteInput.setValue('Catatan sementara')
    expect((noteInput.element as HTMLInputElement).value).toBe(
      'Catatan sementara',
    )

    const prevDayBtn = wrapper.find('button[aria-label="Hari sebelumnya"]')
    await prevDayBtn.trigger('click')
    await flushPromises()

    const resetInput = wrapper.find('input[placeholder="Catatan..."]')
    expect((resetInput.element as HTMLInputElement).value).toBe('')
    await resetInput.setValue(' ')

    const saveBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Simpan Kehadiran'))
    expect(saveBtn).toBeDefined()
    await saveBtn!.trigger('click')
    await flushPromises()

    expect(mockedBulkSave).toHaveBeenCalledTimes(1)
    expect(mockedBulkSave.mock.calls[0]?.[0].records).toEqual([
      { enrollmentId: 'enr-1', status: 'PRESENT', note: null },
    ])
  })

  it('offers the classes the person may record, with the number of students when known', async () => {
    granted.add('attendances.manage')
    granted.add('semesters.read')
    granted.add('enrollments.read')
    granted.add('students.read')
    routeQuery.grade = 'grd-1'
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
    mockedClassrooms.mockResolvedValue([
      classroom('VII-A', 'VII-A'),
      classroom('VII-B', 'VII-B'),
      classroom('VII-C', 'VII-C', false),
    ])
    vi.mocked(studentApi.count).mockImplementation((query) =>
      query.classroomId === 'VII-A'
        ? Promise.resolve(32)
        : Promise.reject(new Error('down')),
    )

    const wrapper = mountView()
    await flushPromises()

    expect(mockedClassrooms).toHaveBeenCalledWith('sem-1')
    expect(wrapper.text()).toContain('VII-B')
    expect(wrapper.text()).not.toContain('VII-C')
    expect(wrapper.text()).toContain('32 siswa')
    expect(new Set(wrapper.text().match(/\d+ siswa/g))).toEqual(
      new Set(['32 siswa']),
    )
    expect(studentApi.count).toHaveBeenCalledWith({
      classroomId: 'VII-A',
      semesterId: 'sem-1',
    })
  })

  it('clears stale rows and shows error alert when new date fetch fails', async () => {
    granted.add('attendances.manage')
    granted.add('semesters.read')
    granted.add('enrollments.read')
    routeQuery.grade = 'grd-1'
    routeQuery.classroom = 'cls-1'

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
    mockedClassrooms.mockResolvedValue([classroom('cls-1', '7A')])
    mockedEnrollments.mockResolvedValue([
      {
        id: 'enr-1',
        studentId: 'stu-1',
        classroomId: 'cls-1',
        semesterId: 'sem-1',
        status: 'ACTIVE',
        enrolledAt: '2026-07-01T00:00:00Z',
        student: {
          id: 'stu-1',
          nis: '241001',
          userId: 'u-1',
          user: {
            id: 'u-1',
            username: '241001',
            isActive: true,
            profile: { name: 'Ahmad Fauzi' },
          },
        },
      },
    ])
    mockedAttendances.mockResolvedValue([])
    mockedSuggestions.mockResolvedValue({
      available: true,
      date: '2026-08-10',
      suggestions: [],
      unscannedEnrollmentIds: [],
    })

    const wrapper = mountView()
    await flushPromises()
    expect(wrapper.text()).toContain('Ahmad Fauzi')

    mockedAttendances.mockRejectedValueOnce(new Error('network fail'))
    await wrapper.find('button[aria-label="Hari sebelumnya"]').trigger('click')
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).not.toContain('Ahmad Fauzi')
  })
})
