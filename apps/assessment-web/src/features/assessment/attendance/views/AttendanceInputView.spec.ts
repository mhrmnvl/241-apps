// @vitest-environment happy-dom
import { h, reactive } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { classroomApi } from '@/features/lookup/classroom/api/classroomApi'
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

vi.mock('@/features/lookup/classroom/api/classroomApi', () => ({
  classroomApi: { listAll: vi.fn() },
}))

vi.mock('@/features/lookup/classroom/api/studentEnrollmentApi', () => ({
  studentEnrollmentApi: { listAll: vi.fn() },
}))

vi.mock('@/features/lookup/student/api/studentApi', () => ({
  studentApi: { count: vi.fn() },
}))

vi.mock('../api/attendanceApi', () => ({
  attendanceApi: {
    listAttendances: vi.fn(),
    getGateSuggestions: vi.fn(),
    bulkUpsertAttendances: vi.fn(),
  },
}))

const mockedSemesters = vi.mocked(semesterApi.listAll)
const mockedClassrooms = vi.mocked(classroomApi.listAll)
const mockedEnrollments = vi.mocked(studentEnrollmentApi.listAll)
const mockedAttendances = vi.mocked(attendanceApi.listAttendances)
const mockedSuggestions = vi.mocked(attendanceApi.getGateSuggestions)
const mockedBulkSave = vi.mocked(attendanceApi.bulkUpsertAttendances)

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
    granted.add('classrooms.read')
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
    granted.add('classrooms.read')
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
    mockedClassrooms.mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        displayName: '7A',
        academicYearId: 'ay-1',
        academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
        gradeId: 'grd-1',
        grade: { id: 'grd-1', level: 7, name: 'Kelas 7', isActive: true },
        capacity: 30,
        isActive: true,
        classroomSupervisors: [],
      },
    ])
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

    const saveBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Simpan Kehadiran'))
    expect(saveBtn).toBeDefined()
    await saveBtn!.trigger('click')
    await flushPromises()

    expect(mockedBulkSave).toHaveBeenCalledTimes(1)
  })

  it('shows how many students a class has, and nothing when that is unknown', async () => {
    granted.add('attendances.manage')
    granted.add('semesters.read')
    granted.add('classrooms.read')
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
    mockedClassrooms.mockResolvedValue(
      ['VII-A', 'VII-B'].map((code) => ({
        id: code,
        code,
        name: code,
        gradeId: 'grd-1',
        academicYearId: 'ay-1',
        grade: { id: 'grd-1', level: 7, name: 'VII', isActive: true },
      })) as Awaited<ReturnType<typeof classroomApi.listAll>>,
    )
    vi.mocked(studentApi.count).mockImplementation((query) =>
      query.classroomId === 'VII-A'
        ? Promise.resolve(32)
        : Promise.reject(new Error('down')),
    )

    const wrapper = mountView()
    await flushPromises()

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
    granted.add('classrooms.read')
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
    mockedClassrooms.mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        displayName: '7A',
        academicYearId: 'ay-1',
        academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
        gradeId: 'grd-1',
        grade: { id: 'grd-1', level: 7, name: 'Kelas 7', isActive: true },
        capacity: 30,
        isActive: true,
        classroomSupervisors: [],
      },
    ])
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
