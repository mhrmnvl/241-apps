// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import ApplicationDetailView from './ApplicationDetailView.vue'

const mocks = vi.hoisted(() => ({
  getApplicationDetail: vi.fn(),
  verifyApplicationDocument: vi.fn(),
  verifyApplicationPayment: vi.fn(),
  requestApplicationRevision: vi.fn(),
  verifyApplication: vi.fn(),
  acceptApplication: vi.fn(),
  rejectApplication: vi.fn(),
  enrollApplication: vi.fn(),
  getFormOptions: vi.fn(),
}))

vi.mock('../api/applicationAdminApi', () => ({
  getApplicationDetail: mocks.getApplicationDetail,
  verifyApplicationDocument: mocks.verifyApplicationDocument,
  verifyApplicationPayment: mocks.verifyApplicationPayment,
  requestApplicationRevision: mocks.requestApplicationRevision,
  verifyApplication: mocks.verifyApplication,
  acceptApplication: mocks.acceptApplication,
  rejectApplication: mocks.rejectApplication,
  enrollApplication: mocks.enrollApplication,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getFormOptions: mocks.getFormOptions,
  getFileBlob: vi.fn(),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('ApplicationDetailView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.getFormOptions.mockResolvedValue({
      bankAccounts: [],
      competitionFields: [],
      competitionLevels: [],
      disabilityTypes: [],
      domiciles: [],
      educations: [],
      financingSources: [],
      incomeRanges: [],
      occupations: [],
      parentLifeStatuses: [{ id: 'ls-alive', name: 'Masih hidup' }],
      parentResidences: [],
      religions: [{ id: 'rel-1', name: 'Islam' }],
      scholarshipCategories: [],
      scholarshipProviderTypes: [],
      specialNeeds: [],
      studentResidences: [],
      transportations: [],
      travelDistances: [],
      travelTimes: [],
    })
  })

  it('renders duplicate NIK warning, applicant summary, assisted form link, and permission-gated actions', async () => {
    mocks.getApplicationDetail.mockResolvedValue({
      id: 'app-1',
      userId: 'u-1',
      waveId: 'w-1',
      registrationNumber: 'PPDB-2026-0001',
      fullName: 'Budi Santoso',
      nik: '3204010101140001',
      status: 'DRAFT',
      duplicateNikCount: 2,
      waveIsFull: false,
      createdAt: '2026-05-01T00:00:00Z',
      updatedAt: '2026-05-01T00:00:00Z',
      parents: [],
      achievements: [],
      scholarships: [],
      documents: [],
      documentTypes: [],
      wave: {
        id: 'w-1',
        code: 'G1',
        name: 'Gelombang 1',
        registrationFee: 150000,
        startDate: '2026-05-01T00:00:00Z',
        endDate: '2026-07-01T00:00:00Z',
        quota: 100,
      },
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/applicants', component: { template: '<div />' } },
        { path: '/admin/applicants/:id', component: ApplicationDetailView },
        {
          path: '/admin/applicants/:id/form',
          component: { template: '<div />' },
        },
        { path: '/admin/payments/new', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/applicants/app-1')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, ApplicationDetailView },
      template: '<TooltipProvider><ApplicationDetailView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.text()).toContain('NIK ganda')
    expect(wrapper.text()).toContain('Isi Formulir')
  }, 15_000)
})
