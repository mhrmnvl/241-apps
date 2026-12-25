// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { rdmApi } from '@/features/assessment/rdm'
import InstitutionDashboard from './InstitutionDashboard.vue'

const canMock = vi.fn<(perm: string) => boolean>()
const getInstitutionDashboardMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: canMock }),
}))

vi.mock('../api/myDashboardApi', () => ({
  myDashboardApi: {
    getInstitutionDashboard: () => getInstitutionDashboardMock(),
  },
}))

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(InstitutionDashboard, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: { RouterLink: { template: '<a><slot /></a>' } },
    },
  })
}

describe('InstitutionDashboard', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    canMock.mockReturnValue(false)
    getInstitutionDashboardMock.mockReset()
  })

  it('renders destructive alert when institution query fails', async () => {
    getInstitutionDashboardMock.mockRejectedValue(new Error('network'))
    const wrapper = mountView()
    await flushPromises()
    expect(wrapper.text()).toContain('Gagal memuat data dasbor.')
  })

  it('renders KPIs, completeness table, and Rapor & RDM summary', async () => {
    canMock.mockImplementation(
      (perm) =>
        perm === 'teaching-assignments.read' ||
        perm === 'homeroom-records.read' ||
        perm === 'assessment-items.rdm-push-all',
    )
    getInstitutionDashboardMock.mockResolvedValue({
      semester: { id: 's1', name: 'Ganjil', academicYearName: '2026/2027' },
      scoreCompleteness: [
        { classroomId: 'c1', classroomName: 'VII-A', filled: 15, expected: 20 },
      ],
      attendanceToday: {
        present: 0,
        sick: 0,
        permit: 0,
        absent: 0,
        date: '2026-12-14',
      },
      examScores: { published: 10, unpublished: 5 },
    })
    vi.spyOn(rdmApi, 'pushStatus').mockResolvedValue([
      {
        teachingAssignmentId: 'ta-1',
        classroomCode: 'VII-A',
        subjectName: 'Matematika',
        teacherName: 'Guru A',
        accountVerified: true,
        hasSnapshot: true,
        status: 'SUCCESS',
        lastPush: {
          status: 'SUCCESS',
          pushedAt: '2026-12-14T00:00:00Z',
          stage: null,
          errorMessage: null,
        },
      },
      {
        teachingAssignmentId: 'ta-2',
        classroomCode: 'VII-A',
        subjectName: 'IPA',
        teacherName: 'Guru B',
        accountVerified: true,
        hasSnapshot: true,
        status: 'READY',
        lastPush: null,
      },
    ] as never)

    const wrapper = mountView()
    await flushPromises()
    expect(wrapper.text()).toContain('Ganjil 2026/2027')
    expect(wrapper.text()).toContain('75%')
    expect(wrapper.text()).toContain('10 / 15')
    expect(wrapper.text()).toContain('1 / 2')
    expect(wrapper.text()).toContain('VII-A')
    expect(wrapper.text()).toContain('15 / 20')
    expect(wrapper.text()).toContain('10 siswa')
    expect(wrapper.text()).toContain('1 mapel')
  })
})
