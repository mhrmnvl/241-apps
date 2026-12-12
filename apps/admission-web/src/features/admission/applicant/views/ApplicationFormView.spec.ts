// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import ApplicationFormView from './ApplicationFormView.vue'

const mocks = vi.hoisted(() => ({
  getMyApplication: vi.fn(),
  updateMyApplication: vi.fn(),
  submitMyApplication: vi.fn(),
  uploadMyAttachment: vi.fn(),
  uploadMyDocument: vi.fn(),
  uploadMyPaymentProof: vi.fn(),
}))

vi.mock('../api/myApplicationApi', () => ({
  getMyApplication: mocks.getMyApplication,
  updateMyApplication: mocks.updateMyApplication,
  submitMyApplication: mocks.submitMyApplication,
  uploadMyAttachment: mocks.uploadMyAttachment,
  uploadMyDocument: mocks.uploadMyDocument,
  uploadMyPaymentProof: mocks.uploadMyPaymentProof,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getFormOptions: vi.fn().mockResolvedValue({
    bankAccounts: [],
    competitionFields: [],
    competitionLevels: [],
    disabilityTypes: [],
    domiciles: [],
    educations: [],
    financingSources: [{ id: 'fin-1', name: 'Orang Tua' }],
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
  }),
  getProvinces: vi.fn().mockResolvedValue([]),
  getRegionChildren: vi.fn().mockResolvedValue([]),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => perm === 'admissions.apply',
  }),
}))

describe('ApplicationFormView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
  })

  it('hydrates draft application, shows step navigation, and blocks step advance when personal fields are invalid', async () => {
    mocks.getMyApplication.mockResolvedValue({
      id: 'app-1',
      userId: 'u-1',
      waveId: 'w-1',
      registrationNumber: 'PPDB-2026-0001',
      fullName: 'Budi Santoso',
      birthDate: '2014-05-01T00:00:00Z',
      status: 'DRAFT',
      createdAt: '2026-05-01T00:00:00Z',
      updatedAt: '2026-05-01T00:00:00Z',
      parents: [],
      achievements: [],
      scholarships: [],
      documents: [],
      documentTypes: [],
      waveIsFull: false,
      wave: {
        id: 'w-1',
        code: 'G1',
        name: 'Gelombang 1',
        registrationFee: 150000,
        startDate: '2026-05-01T00:00:00Z',
        endDate: '2099-07-01T00:00:00Z',
        quota: 100,
      },
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/registration', component: { template: '<div />' } },
        { path: '/registration/form', component: ApplicationFormView },
      ],
    })
    await router.push('/registration/form')
    await router.isReady()

    const wrapper = mount(ApplicationFormView, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Formulir Pendaftaran')
    expect(wrapper.text()).toContain('PPDB-2026-0001')
    expect(wrapper.text()).toContain('Data Diri')

    const nextBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Selanjutnya'))
    expect(nextBtn).toBeDefined()
    await nextBtn?.trigger('click')
    await flushPromises()
    expect(mocks.updateMyApplication).not.toHaveBeenCalled()
  })
})
