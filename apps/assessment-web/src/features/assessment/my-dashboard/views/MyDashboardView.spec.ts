// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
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
    expect(wrapper.text()).toContain('15/20 (75%)')
    expect(getMyDashboardMock).not.toHaveBeenCalled()
  })

  it('renders EmployeeDashboard when dashboards.read-own returns employee payload', async () => {
    canMock.mockImplementation((perm) => perm === 'dashboards.read-own')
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
        ungradedAssessments: [],
        ungradedTotal: 0,
      },
    })

    const wrapper = mountDashboard()
    await flushPromises()
    expect(wrapper.text()).toContain('Kelas Diampu')
    expect(wrapper.text()).toContain('VII-A')
    expect(wrapper.text()).toContain('28 siswa')
  })

  it('shows empty state when no dashboard permissions are granted', async () => {
    canMock.mockReturnValue(false)
    const wrapper = mountDashboard()
    await flushPromises()
    expect(wrapper.text()).toContain('Belum ada dasbor')
    expect(getMyDashboardMock).not.toHaveBeenCalled()
  })
})
