// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import { casesApi } from '../api/casesApi'
import CaseDetailView from '../views/CaseDetailView.vue'

type CaseDetailDto = components['schemas']['CaseDetailDto']
type CounselingSessionDto = components['schemas']['CounselingSessionDto']

const SAMPLE_CASE_DETAIL: CaseDetailDto = {
  id: 'case-1',
  caseNumber: 'BK-2026-0001',
  studentId: 'stu-1',
  studentUserId: 'usr-s1',
  studentName: 'Zaid Al-Ghazali',
  studentNis: '241101',
  classroomId: 'cls-8a',
  classroomName: 'VIII-A',
  semesterId: 'sem-1',
  category: 'DISCIPLINE',
  source: 'HOMEROOM_REFERRAL',
  title: 'Pendampingan Kedisiplinan Santri',
  summary: 'Ringkasan kasus non-sensitif untuk koordinasi wali kelas.',
  status: 'IN_PROGRESS',
  assignedCounselorUserId: 'usr-bk',
  assignedCounselorName: 'Ustadz Hasan',
  openedOn: '2026-12-01',
  closedOn: null,
  incidentCount: 1,
  sessionCount: 1,
  linkedIncidents: [
    {
      id: 'inc-1',
      kind: 'VIOLATION',
      ethicsRuleId: 'eth-1',
      ethicsRuleCode: 'ET-01',
      ethicsRuleTitle: 'Terlambat Apel Pagi',
      occurredOn: '2026-11-28',
      occurredTime: '07:15:00',
      severity: 'LIGHT',
      points: 5,
      summary: 'Terlambat apel pagi tiga kali berturut-turut',
      status: 'FOLLOW_UP',
    },
  ],
  createdAt: '2026-12-01T08:00:00Z',
  updatedAt: '2026-12-01T08:00:00Z',
}

const SAMPLE_SESSIONS: CounselingSessionDto[] = [
  {
    id: 'ses-1',
    caseId: 'case-1',
    sessionDate: '2026-12-02',
    sessionTime: '09:30',
    method: 'INDIVIDUAL',
    location: 'Ruang BK',
    attendeesSummary: 'Santri & Guru BK',
    confidentialNotes: 'Santri menyampaikan tekanan keluarga di rumah.',
    assessment: 'Butuh pendampingan rutin mingguan',
    actionPlan: 'Jadwal konseling lanjutan pekan depan',
    nextFollowUpDate: '2026-12-09',
    counselorUserId: 'usr-bk',
    counselorName: 'Ustadz Hasan',
    createdAt: '2026-12-02T02:30:00Z',
    updatedAt: '2026-12-02T02:30:00Z',
  },
]

async function mountCaseDetail(permissions: string[]) {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    identifier: 'bk1',
    isActive: true,
    name: 'Pengguna Kasus',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/cases', component: { template: '<div />' } },
      { path: '/cases/:id', component: CaseDetailView },
      { path: '/students/:studentId', component: { template: '<div />' } },
      { path: '/incidents/:id', component: { template: '<div />' } },
      { path: '/letters/create', component: { template: '<div />' } },
    ],
  })
  await router.push('/cases/case-1')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(CaseDetailView))
    },
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, router }
}

describe('CaseDetailView confidential session privacy', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('hides Catatan Sesi BK tab and never calls listSessions when user lacks counseling-sessions.read-sensitive', async () => {
    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockImplementation((path) => {
        if (path === '/counseling-cases/{id}') {
          return Promise.resolve({
            data: {
              statusCode: 200,
              message: 'Success',
              data: SAMPLE_CASE_DETAIL,
            },
            response: new Response(null, { status: 200 }),
          })
        }
        if (path === '/counseling-references/employees') {
          return Promise.resolve({
            data: { statusCode: 200, message: 'Success', data: [] },
            response: new Response(null, { status: 200 }),
          })
        }
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SAMPLE_SESSIONS },
          response: new Response(null, { status: 200 }),
        })
      })
    const listSessionsSpy = vi.spyOn(casesApi, 'listSessions')

    const { wrapper } = await mountCaseDetail(['counseling-cases.read'])
    await flushPromises()

    expect(wrapper.text()).toContain('Pendampingan Kedisiplinan Santri')
    expect(wrapper.text()).toContain('BK-2026-0001')
    expect(wrapper.text()).toContain('Ringkasan & Insiden Terkait')
    expect(wrapper.text()).not.toContain('Catatan Sesi BK')
    expect(
      wrapper
        .findAll('[role="tab"]')
        .some((el) => el.text().includes('Catatan Sesi BK')),
    ).toBe(false)
    expect(wrapper.find('[data-testid="manage-case-incidents"]').exists()).toBe(
      false,
    )
    expect(listSessionsSpy).toHaveBeenCalledTimes(0)
    expect(
      getSpy.mock.calls.some(
        (call) => call[0] === '/counseling-cases/{id}/sessions',
      ),
    ).toBe(false)

    wrapper.unmount()
  })

  it('renders Catatan Sesi BK tab and session notes when user holds counseling-sessions.read-sensitive', async () => {
    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-cases/{id}') {
        return Promise.resolve({
          data: {
            statusCode: 200,
            message: 'Success',
            data: SAMPLE_CASE_DETAIL,
          },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-references/employees') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: [] },
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_SESSIONS },
        response: new Response(null, { status: 200 }),
      })
    })
    const listSessionsSpy = vi.spyOn(casesApi, 'listSessions')

    const { wrapper } = await mountCaseDetail([
      'counseling-cases.read',
      'counseling-sessions.read-sensitive',
    ])
    await flushPromises()

    const sessionsTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Catatan Sesi BK'))
    expect(sessionsTab).toBeDefined()

    await sessionsTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    expect(listSessionsSpy).toHaveBeenCalledWith('case-1')
    expect(wrapper.text()).toContain(
      'Santri menyampaikan tekanan keluarga di rumah.',
    )
    expect(wrapper.find('[data-testid="add-session-button"]').exists()).toBe(
      false,
    )

    wrapper.unmount()
  })

  it('shows session create action when user holds counseling-sessions.manage', async () => {
    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-cases/{id}') {
        return Promise.resolve({
          data: {
            statusCode: 200,
            message: 'Success',
            data: SAMPLE_CASE_DETAIL,
          },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-references/employees') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: [] },
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_SESSIONS },
        response: new Response(null, { status: 200 }),
      })
    })

    const { wrapper } = await mountCaseDetail([
      'counseling-cases.read',
      'counseling-sessions.read-sensitive',
      'counseling-sessions.manage',
    ])
    await flushPromises()

    const sessionsTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Catatan Sesi BK'))
    await sessionsTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    expect(wrapper.find('[data-testid="add-session-button"]').exists()).toBe(
      true,
    )

    wrapper.unmount()
  })
})
