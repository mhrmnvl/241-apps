// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { finalScoreApi } from '@/features/assessment/final-score'
import { reportCardApi } from '@/features/assessment/report-card/api/reportCardApi'
import { studentScoreApi } from '@/features/assessment/student-score/api/studentScoreApi'
import MyDashboardView from './MyDashboardView.vue'

const canMock = vi.fn<(perm: string) => boolean>()
const getMyDashboardMock = vi.fn()
const getInstitutionDashboardMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: canMock }),
}))

vi.mock('../api/myDashboardApi', () => ({
  myDashboardApi: {
    getMyDashboard: () => getMyDashboardMock(),
    getInstitutionDashboard: () => getInstitutionDashboardMock(),
  },
}))

function mountDashboard() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(MyDashboardView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: { RouterLink: { template: '<a><slot /></a>' } },
    },
  })
}

describe('MyDashboardView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    canMock.mockReset()
    getMyDashboardMock.mockReset()
    getInstitutionDashboardMock.mockReset()
  })

  it('renders InstitutionDashboard when dashboards.read is granted', async () => {
    canMock.mockImplementation((perm) => perm === 'dashboards.read')
    getInstitutionDashboardMock.mockResolvedValue({
      semester: { id: 's1', name: 'Ganjil 2026/2027' },
      scoreCompleteness: [
        { classroomId: 'c1', classroomName: 'VII-A', filled: 15, expected: 20 },
      ],
      attendanceToday: {
        present: 18,
        sick: 1,
        permit: 1,
        absent: 0,
        date: '2026-12-14',
      },
      examScores: { published: 10, unpublished: 5 },
    })

    const wrapper = mountDashboard()
    await flushPromises()
    expect(wrapper.text()).toContain('Ganjil 2026/2027')
    expect(wrapper.text()).toContain('VII-A')
    expect(wrapper.text()).toContain('15 / 20')
    expect(wrapper.text()).toContain('75%')
    expect(getMyDashboardMock).not.toHaveBeenCalled()
  })

  it('renders EmployeeDashboard with homeroom summary and ungraded table', async () => {
    canMock.mockImplementation(
      (perm) =>
        perm === 'dashboards.read-own' ||
        perm === 'teaching-assignments.read' ||
        perm === 'homeroom-records.read' ||
        perm === 'student-scores.read' ||
        perm === 'report-cards.read',
    )
    getMyDashboardMock.mockResolvedValue({
      semester: { id: 's1', name: 'Ganjil' },
      today: { date: '2026-12-14', isWeeklyHoliday: false },
      student: null,
      employee: {
        todayLessons: [],
        load: { classroomCount: 3, subjectCount: 2 },
        supervisedClassrooms: [
          { id: 'c1', code: 'VII-A', name: 'Kelas 7A', studentCount: 28 },
        ],
        ungradedAssessments: [
          {
            id: 'a1',
            name: 'Sumatif 1',
            subjectName: 'Matematika',
            classroomCode: 'VII-A',
            gradedCount: 20,
            studentCount: 28,
          },
        ],
        ungradedTotal: 1,
        unsubmittedCount: 2,
      },
    })
    vi.spyOn(finalScoreApi, 'getClassroom').mockResolvedValue({
      classroomId: 'c1',
      semesterId: 's1',
      isLocked: false,
      subjects: [
        {
          subjectId: 'sub1',
          name: 'Matematika',
          submission: { submittedAt: '2026-12-10T00:00:00Z' },
          submissionStatus: 'SUBMITTED',
        },
        {
          subjectId: 'sub2',
          name: 'IPA',
          submission: null,
          submissionStatus: 'NOT_SUBMITTED',
        },
      ],
    } as never)
    vi.spyOn(reportCardApi, 'getReportCards').mockResolvedValue({
      data: [],
      meta: {
        total: 28,
        page: 1,
        limit: 1,
        summary: { averageScore: 85, published: 14, draft: 14 },
      },
    })

    const wrapper = mountDashboard()
    await flushPromises()
    expect(wrapper.text()).toContain('Kelas Diampu')
    expect(wrapper.text()).toContain('3 kelas')
    expect(wrapper.text()).toContain('2 mapel')
    expect(wrapper.text()).toContain('1 penilaian')
    expect(wrapper.text()).toContain('Belum Dikirim')
    expect(wrapper.text()).toContain('2 kelas')
    expect(wrapper.text()).toContain('Wali Kelas')
    expect(wrapper.text()).toContain('VII-A')
    expect(wrapper.text()).toContain('28 siswa')
    expect(wrapper.text()).toContain('1 / 2')
    expect(wrapper.text()).toContain('14 / 28')
    expect(wrapper.text()).toContain('Sumatif 1')
    expect(wrapper.text()).toContain('20 / 28')
  })

  it('renders StudentDashboard with learning summary (absence, conduct, activities, achievements)', async () => {
    canMock.mockImplementation(
      (perm) =>
        perm === 'dashboards.read-own' ||
        perm === 'student-scores.read-own' ||
        perm === 'report-cards.read-own',
    )
    getMyDashboardMock.mockResolvedValue({
      semester: { id: 's1', name: 'Ganjil' },
      today: { date: '2026-12-14', isWeeklyHoliday: false },
      student: {
        classroom: { id: 'c1', code: 'IX-A', name: 'IX-A' },
        todayLessons: [],
        attendanceSummary: {
          present: 0,
          sick: 0,
          permit: 0,
          absent: 0,
          total: 0,
        },
        latestScores: [],
      },
      employee: null,
    })
    vi.spyOn(studentScoreApi, 'listMyScores').mockResolvedValue([])
    vi.spyOn(reportCardApi, 'listAllMine').mockResolvedValue({
      data: [],
      meta: {
        total: 0,
        page: 1,
        limit: 100,
        summary: { averageScore: null, published: 0, draft: 0 },
      },
    })
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockResolvedValue({
      semesterId: 's1',
      academicYearName: '2026/2027',
      semesterName: 'Ganjil',
      classroomCode: 'IX-A',
      absence: { sickDays: 2, excusedDays: 1, absentDays: 0 },
      personality: [
        { aspect: 'Ibadah', letter: 'A', description: 'Sangat Baik' },
        { aspect: 'Akhlak', letter: 'B', description: 'Baik' },
      ],
      homeroomNote: null,
      extracurriculars: [
        { name: 'Pramuka', predicate: 'A', description: 'Aktif' },
      ],
      cocurriculars: [
        {
          dimension: 'Cinta Ilmu',
          level: 'SB',
          predicate: 'Sangat Baik',
          description: 'Antusias',
        },
      ],
      cocurricularNote: null,
      achievements: [
        { name: 'Olimpiade Sains', field: 'IPA', level: 'Provinsi', rank: '1' },
      ],
    })

    const wrapper = mountDashboard()
    await flushPromises()
    expect(wrapper.text()).toContain('Ketidakhadiran')
    expect(wrapper.text()).toContain('3 hari')
    expect(wrapper.text()).toContain('Ekstrakurikuler')
    expect(wrapper.text()).toContain('1 kegiatan')
    expect(wrapper.text()).toContain('Kokurikuler')
    expect(wrapper.text()).toContain('1 dimensi')
    expect(wrapper.text()).toContain('Prestasi')
    expect(wrapper.text()).toContain('1 prestasi')
  })

  it('shows empty state when no dashboard permissions are granted', async () => {
    canMock.mockReturnValue(false)
    const wrapper = mountDashboard()
    await flushPromises()
    expect(wrapper.text()).toContain('Belum ada dasbor')
    expect(getMyDashboardMock).not.toHaveBeenCalled()
  })
})
