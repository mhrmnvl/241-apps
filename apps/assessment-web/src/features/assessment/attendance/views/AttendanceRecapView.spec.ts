// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { classroomApi } from '@/features/lookup/classroom/api/classroomApi'
import { semesterApi } from '@/features/lookup/semester/api/semesterApi'
import { attendanceApi } from '../api/attendanceApi'
import AttendanceRecapView from './AttendanceRecapView.vue'

const granted = new Set<string>()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...perms: string[]) => perms.some((perm) => granted.has(perm)),
  }),
  useAuthSession: () => ({
    hasPermission: (perm: string) => granted.has(perm),
  }),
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

vi.mock('../api/attendanceApi', () => ({
  attendanceApi: {
    getRecap: vi.fn(),
    getMonthlyTrend: vi.fn(),
  },
}))

const mockedSemesters = vi.mocked(semesterApi.listAll)
const mockedClassrooms = vi.mocked(classroomApi.listAll)
const mockedGetRecap = vi.mocked(attendanceApi.getRecap)
const mockedGetTrend = vi.mocked(attendanceApi.getMonthlyTrend)

const semester = {
  id: 'sem-1',
  academicYearId: 'ay-1',
  typeId: 'st-1',
  startDate: '2026-07-01',
  endDate: '2026-12-31',
  isActive: true,
  academicYear: { id: 'ay-1', name: '2026/2027' },
  type: { id: 'st-1', name: 'Ganjil', sequence: 1 },
}
const classroom = {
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
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(AttendanceRecapView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })
}

describe('AttendanceRecapView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    granted.clear()
  })

  it('shows inline permission alert and never calls /attendances/recap when semesters.read is absent', async () => {
    granted.add('attendances.read')
    granted.add('classrooms.read')

    const wrapper = mountView()
    await flushPromises()

    expect(mockedSemesters).not.toHaveBeenCalled()
    expect(mockedGetRecap).not.toHaveBeenCalled()
    expect(mockedGetTrend).not.toHaveBeenCalled()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('semesters.read')
  })

  it('renders recap table without NIS column and uses Cari nama siswa search label', async () => {
    granted.add('attendances.read')
    granted.add('semesters.read')
    granted.add('classrooms.read')

    mockedSemesters.mockResolvedValue([semester])
    mockedClassrooms.mockResolvedValue([classroom])
    mockedGetRecap.mockResolvedValue({
      classPercentage: 87.5,
      students: [
        {
          enrollmentId: 'enr-1',
          studentName: 'Ahmad Fauzi',
          PRESENT: 18,
          SICK: 1,
          EXCUSED: 0,
          ABSENT: 1,
          LATE: 0,
          total: 20,
          percentage: 90,
        },
      ],
    })
    mockedGetTrend.mockResolvedValue([
      {
        year: 2026,
        month: 8,
        monthLabel: 'Agustus',
        PRESENT: 18,
        SICK: 1,
        EXCUSED: 0,
        ABSENT: 1,
        LATE: 0,
        total: 20,
        percentage: 90,
      },
    ])

    const wrapper = mountView()
    await flushPromises()

    const headers = wrapper.findAll('th').map((th) => th.text().trim())
    expect(headers).toContain('Nama Siswa')
    expect(headers).not.toContain('NIS')
    expect(wrapper.html()).toContain('Cari nama siswa')
    expect(wrapper.text()).toContain('Ahmad Fauzi')
    expect(wrapper.text()).toContain('87.5%')
  })

  it('asks for every classroom in one recap and one trend request', async () => {
    for (const code of ['attendances', 'semesters', 'classrooms']) {
      granted.add(`${code}.read`)
    }
    mockedSemesters.mockResolvedValue([semester])
    mockedClassrooms.mockResolvedValue([
      classroom,
      { ...classroom, id: 'cls-2', code: '7B' },
    ])
    mockedGetRecap.mockResolvedValue({ classPercentage: 0, students: [] })
    mockedGetTrend.mockResolvedValue([])

    mountView()
    await flushPromises()

    expect(mockedGetRecap).toHaveBeenCalledTimes(1)
    expect(mockedGetRecap.mock.calls[0]?.[0]).toMatchObject({
      classroomIds: 'cls-1,cls-2',
      semesterId: 'sem-1',
    })
    expect(mockedGetTrend.mock.calls.map(([params]) => params)).toEqual([
      { classroomIds: 'cls-1,cls-2', semesterId: 'sem-1' },
    ])
  })
})
