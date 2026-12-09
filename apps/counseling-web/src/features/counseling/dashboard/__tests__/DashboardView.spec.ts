// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { Select } from '@mts241alikhlash/ui/select'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import DashboardView from '../views/DashboardView.vue'

type SemesterRef = components['schemas']['SemesterRef']
type CounselingDashboardSummaryDto =
  components['schemas']['CounselingDashboardSummaryDto']

const SEMESTERS: SemesterRef[] = [
  {
    id: 'sem-active',
    name: 'Ganjil 2026/2027',
    isActive: true,
    academicYearId: 'ay-26',
    academicYearName: '2026/2027',
    startDate: '2026-07-15',
    endDate: '2026-12-20',
    typeName: 'Ganjil',
  },
  {
    id: 'sem-prev',
    name: 'Genap 2025/2026',
    isActive: false,
    academicYearId: 'ay-25',
    academicYearName: '2025/2026',
    startDate: '2026-01-05',
    endDate: '2026-06-20',
    typeName: 'Genap',
  },
]

const SUMMARY_ACTIVE: CounselingDashboardSummaryDto = {
  semesterId: 'sem-active',
  academicYearLabel: '2026/2027',
  openIncidentsCount: 14,
  monthlyTardinessCount: 9,
  activeCasesCount: 4,
  issuedLettersCount: 7,
  issuedLettersByType: [
    { letterType: 'WARNING_LETTER', count: 3 },
    { letterType: 'DISPENSATION', count: 4 },
  ],
  studentsCurrentlyOutCount: 2,
  attentionStudents: [
    {
      studentId: 'stu-101',
      studentNis: '241101',
      studentName: 'Zaid Al-Ghazali',
      classroomName: 'VIII-A',
      violationCount: 5,
      tardinessCount: 3,
      totalPoints: 45,
      activeWarningLevel: 2,
    },
  ],
  recentActivities: [
    {
      id: 'act-55',
      title: 'LDKS Pengurus OSIS',
      category: 'LDKS',
      semesterId: 'sem-active',
      academicYearLabel: '2026/2027',
      startDate: '2026-11-10',
      endDate: '2026-11-12',
      location: 'Aula Madrasah',
      picNameSnapshot: 'Ust. Salman',
      participantCount: 40,
      status: 'COMPLETED',
    },
  ],
}

async function mountDashboard() {
  setActivePinia(createPinia())
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: DashboardView },
      { path: '/students/:studentId', component: { template: '<div />' } },
      { path: '/activities/:id', component: { template: '<div />' } },
    ],
  })
  await router.push('/')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(DashboardView)
    },
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, router }
}

describe('DashboardView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('renders KPI counts, semester filter, attention students links to /students/:studentId, and recent activity links', async () => {
    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockImplementation((path) => {
        if (path === '/counseling-references/semesters') {
          return Promise.resolve({
            data: { statusCode: 200, message: 'Success', data: SEMESTERS },
            response: new Response(null, { status: 200 }),
          })
        }
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SUMMARY_ACTIVE },
          response: new Response(null, { status: 200 }),
        })
      })

    const { wrapper, router } = await mountDashboard()
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('14')
    expect(text).toContain('9')
    expect(text).toContain('4')
    expect(text).toContain('7')
    expect(text).toContain('2')

    expect(text).toContain('Zaid Al-Ghazali')
    expect(text).toContain('VIII-A')
    expect(text).toContain('45')
    expect(text).toContain('SP 2')

    const studentLink = wrapper.find('a[href="/students/stu-101"]')
    expect(studentLink.exists()).toBe(true)

    const activityLink = wrapper.find('a[href="/activities/act-55"]')
    expect(activityLink.exists()).toBe(true)
    expect(activityLink.text()).toContain('LDKS Pengurus OSIS')

    const semesterSelect = wrapper.findComponent(Select)
    semesterSelect.vm.$emit('update:modelValue', 'sem-prev')
    await flushPromises()

    expect(router.currentRoute.value.query.semesterId).toBe('sem-prev')
    expect(getSpy).toHaveBeenCalledWith('/counseling-dashboard/summary', {
      params: { query: { semesterId: 'sem-prev' } },
    })

    wrapper.unmount()
  })
})
