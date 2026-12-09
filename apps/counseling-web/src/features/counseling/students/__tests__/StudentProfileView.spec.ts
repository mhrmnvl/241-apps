// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import StudentProfileView from '../views/StudentProfileView.vue'

type StudentGuidanceProfileDto =
  components['schemas']['StudentGuidanceProfileDto']
type SemesterRef = components['schemas']['SemesterRef']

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
]

const SAMPLE_PROFILE: StudentGuidanceProfileDto = {
  studentId: 'stu-101',
  studentUserId: 'usr-101',
  studentNis: '241101',
  studentName: 'Zaid Al-Ghazali',
  classroomName: 'VIII-A',
  semesterId: null,
  activeAcademicYearLabel: '2026/2027',
  violationCount: 3,
  tardinessCount: 2,
  semesterPoints: 35,
  cumulativePoints: 80,
  activeWarningLevel: 2,
  warningHistory: [
    {
      id: 'warn-1',
      letterNumber: '012/SP/BK/2026',
      warningLevel: 2,
      status: 'ISSUED',
      letterDate: '2026-10-15',
      academicYearLabel: '2026/2027',
      subject: 'Peringatan Kedua Kedisiplinan',
    },
  ],
  incidents: [
    {
      id: 'inc-1',
      kind: 'VIOLATION',
      semesterId: 'sem-active',
      ethicsRuleId: 'eth-1',
      ethicsRuleCode: 'ET-04',
      ethicsRuleArticle: 'Pasal 4',
      ethicsRuleTitle: 'Keluar Asrama Tanpa Izin',
      occurredOn: '2026-10-10',
      occurredTime: '21:15:00',
      severity: 'MODERATE',
      points: 20,
      summary: 'Keluar area pondok malam hari',
      location: 'Gerbang Selatan',
      actionTaken: 'Pembinaan wali kamar',
      status: 'FOLLOW_UP',
      evidenceCount: 1,
      createdAt: '2026-10-10T14:15:00Z',
    },
  ],
  cases: [
    {
      id: 'case-1',
      caseNumber: 'BK-2026-004',
      semesterId: 'sem-active',
      category: 'DISCIPLINE',
      source: 'STUDENT_AFFAIRS',
      title: 'Pendampingan Kedisiplinan',
      summary: 'Pendampingan bertahap bersama wali kelas',
      status: 'IN_PROGRESS',
      assignedCounselorUserId: 'usr-bk',
      assignedCounselorName: 'Ustadz Hasan',
      openedOn: '2026-10-12',
      closedOn: null,
      sessionCount: 3,
      incidentCount: 1,
      createdAt: '2026-10-12T08:00:00Z',
    },
  ],
  letters: [
    {
      id: 'let-disp-1',
      letterType: 'DISPENSATION',
      warningLevel: null,
      status: 'ISSUED',
      semesterId: 'sem-active',
      academicYearLabel: '2026/2027',
      letterNumber: '021/DISP/BK/2026',
      letterDate: '2026-11-05',
      subject: 'Dispensasi Rombongan Olimpiade Sains',
      subjectKind: 'STUDENT',
      incidentId: null,
      caseId: null,
      activityId: 'act-1',
      hasSignedArchive: true,
      issuedAt: '2026-11-05T07:00:00Z',
      createdAt: '2026-11-05T06:30:00Z',
    },
  ],
  gatePasses: [
    {
      id: 'gp-1',
      passNumber: 'IZN-2026-019',
      semesterId: 'sem-active',
      passDate: '2026-11-02',
      direction: 'EXIT_RETURN',
      reasonCategory: 'FAMILY',
      reason: 'Acara keluarga di Garut',
      departureTime: '09:00:00',
      expectedReturnTime: '17:00:00',
      actualReturnTime: '16:45:00',
      status: 'RETURNED',
      createdAt: '2026-11-02T02:00:00Z',
    },
  ],
}

async function mountProfile(path: string, permissions: string[]) {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    identifier: 'staff1',
    isActive: true,
    name: 'Pengguna Uji',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/students', component: StudentProfileView },
      { path: '/students/:studentId', component: StudentProfileView },
      { path: '/incidents', component: { template: '<div />' } },
      { path: '/cases', component: { template: '<div />' } },
      { path: '/letters', component: { template: '<div />' } },
      { path: '/letters/create', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(StudentProfileView)
    },
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, router }
}

describe('StudentProfileView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('renders SP badge, points, multi-student dispensation letter, cases sessionCount without confidential notes, and hides quick actions for read-only users', async () => {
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
          data: { statusCode: 200, message: 'Success', data: SAMPLE_PROFILE },
          response: new Response(null, { status: 200 }),
        })
      })

    const { wrapper } = await mountProfile('/students/stu-101', [
      'counseling-dashboard.read',
    ])
    await flushPromises()

    const headerText = wrapper.text()
    expect(headerText).toContain('Zaid Al-Ghazali')
    expect(headerText).toContain('241101')
    expect(headerText).toContain('VIII-A')
    expect(headerText).toContain('SP 2')
    expect(headerText).toContain('35')
    expect(headerText).toContain('80')

    expect(wrapper.find('[data-testid="quick-create-incident"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="quick-create-case"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="quick-create-letter"]').exists()).toBe(
      false,
    )

    const lettersTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Surat'))
    expect(lettersTab).toBeDefined()
    await lettersTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    const lettersText = wrapper.text()
    expect(lettersText).toContain('Dispensasi Rombongan Olimpiade Sains')
    expect(lettersText).toContain('Surat Dispensasi')
    expect(lettersText).toContain('012/SP/BK/2026')

    const casesTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Kasus'))
    expect(casesTab).toBeDefined()
    await casesTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    const casesText = wrapper.text()
    expect(casesText).toContain('BK-2026-004')
    expect(casesText).toContain('3 sesi')
    expect(casesText.toLowerCase()).not.toContain('confidentialnotes')

    const fetchedPaths = getSpy.mock.calls.map((call) => call[0])
    expect(fetchedPaths.some((p) => String(p).includes('/sessions'))).toBe(
      false,
    )

    wrapper.unmount()
  })

  it('shows quick-create buttons gated by write permissions', async () => {
    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-references/students') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: [] },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-references/semesters') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SEMESTERS },
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_PROFILE },
        response: new Response(null, { status: 200 }),
      })
    })

    const { wrapper, router } = await mountProfile('/students/stu-101', [
      'counseling-dashboard.read',
      'counseling-incidents.create',
      'counseling-cases.create',
      'counseling-letters.create',
    ])
    await flushPromises()

    expect(wrapper.find('[data-testid="quick-create-incident"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="quick-create-case"]').exists()).toBe(
      true,
    )
    const createLetterBtn = wrapper.find('[data-testid="quick-create-letter"]')
    expect(createLetterBtn.exists()).toBe(true)

    await createLetterBtn.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe(
      '/letters/create?studentId=stu-101',
    )

    wrapper.unmount()
  })

  it('renders student picker on /students landing route and navigates on student selection', async () => {
    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-references/students') {
        return Promise.resolve({
          data: {
            statusCode: 200,
            message: 'Success',
            data: [
              {
                id: 'stu-101',
                userId: 'usr-101',
                nis: '241101',
                nisn: null,
                status: 'ACTIVE',
                fullName: 'Zaid Al-Ghazali',
                gradeId: 'g-8',
                gradeName: 'VIII',
                classroomId: 'cls-8a',
                classroomName: 'VIII-A',
              },
            ],
          },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-references/semesters') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SEMESTERS },
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_PROFILE },
        response: new Response(null, { status: 200 }),
      })
    })

    const { wrapper, router } = await mountProfile('/students', [
      'counseling-dashboard.read',
    ])
    await flushPromises()

    expect(wrapper.text()).toContain('Pilih Santri')
    await wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()
    document.body.querySelector<HTMLButtonElement>('[role="option"]')?.click()
    await flushPromises()

    expect(router.currentRoute.value.path).toBe('/students/stu-101')

    const backButton = wrapper.find('button[aria-label="Pilih Santri"]')
    expect(backButton.exists()).toBe(true)
    await backButton.trigger('click')
    await flushPromises()

    expect(router.currentRoute.value.path).toBe('/students')
    expect(wrapper.get('[role="combobox"]').text()).toContain('Pilih santri')

    await wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()
    document.body.querySelector<HTMLButtonElement>('[role="option"]')?.click()
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/students/stu-101')

    wrapper.unmount()
  })
})
