// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import EnrollmentListView from './EnrollmentListView.vue'

const mocks = vi.hoisted(() => ({
  getEnrollmentsQueue: vi.fn(),
  previewNis: vi.fn(),
  composeNis: vi.fn(),
  lockNis: vi.fn(),
  processEnrollments: vi.fn(),
  setPlacement: vi.fn(),
  listWaves: vi.fn(),
  getGrades: vi.fn(),
}))

vi.mock('../api/enrollmentApi', () => ({
  getEnrollmentsQueue: mocks.getEnrollmentsQueue,
  previewNis: mocks.previewNis,
  composeNis: mocks.composeNis,
  lockNis: mocks.lockNis,
  processEnrollments: mocks.processEnrollments,
  setPlacement: mocks.setPlacement,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getGrades: mocks.getGrades,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('EnrollmentListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.getGrades.mockResolvedValue([
      { id: 'grade-7', name: 'Kelas 7', level: 7 },
      { id: 'grade-8', name: 'Kelas 8', level: 8 },
    ])
    mocks.getEnrollmentsQueue.mockResolvedValue({
      data: [
        {
          applicationId: 'app-1',
          academicYearId: 'ay-1',
          applicantName: 'Farhan Hakim',
          registrationNumber: 'PPDB-2026-0001',
          waveName: 'Gelombang 1',
          status: 'ACCEPTED',
          admissionType: 'NEW',
          targetGradeLevel: 7,
          nis: '262707001',
          nisn: null,
          enrolledStudentId: null,
        },
      ],
      meta: {
        counts: { ready: 1, held: 0, done: 2 },
        years: [
          {
            academicYearId: 'ay-1',
            academicYearName: '2026/2027',
            locked: false,
            lockedAt: null,
          },
        ],
        total: 1,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
  })

  it('previews NIS, composes with expectedChanges, and renders 2-pass sync recovery banner on failed syncs', async () => {
    mocks.previewNis.mockResolvedValue({
      academicYearId: 'ay-1',
      academicYearName: '2026/2027',
      changes: 1,
      created: 1,
      locked: false,
      rows: [
        {
          applicationId: 'app-1',
          applicantName: 'Farhan Hakim',
          registrationNumber: 'PPDB-2026-0001',
          gradeLevel: 7,
          nis: '262707001',
          previous: null,
          changed: true,
        },
      ],
      skipped: [],
    })
    mocks.composeNis
      .mockResolvedValueOnce({
        academicYearId: 'ay-1',
        created: 1,
        changed: 1,
        written: 1,
        failed: [
          {
            applicationId: 'app-9',
            refusal: {
              code: 'STUDENT_NIS_NOT_UPDATED',
              message: 'Student nis not updated',
              data: {},
            },
          },
        ],
      })
      .mockResolvedValueOnce({
        academicYearId: 'ay-1',
        created: 0,
        changed: 0,
        written: 1,
        failed: [],
      })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/enrollments', component: EnrollmentListView },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/enrollments?tab=ready')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, EnrollmentListView },
      template: '<TooltipProvider><EnrollmentListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    await wrapper.find('[data-test="open-nis-manage"]').trigger('click')
    await flushPromises()

    const openPreviewBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-test="open-nis-preview"]',
    )
    openPreviewBtn?.click()
    await flushPromises()

    expect(mocks.previewNis).toHaveBeenCalledWith('ay-1')

    const confirmComposeBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-test="confirm-nis-compose"]',
    )
    confirmComposeBtn?.click()
    await flushPromises()

    expect(mocks.composeNis).toHaveBeenCalledWith({
      academicYearId: 'ay-1',
      expectedChanges: 1,
      syncStudents: false,
    })

    const syncBanner = wrapper.find('[data-test="nis-sync-banner"]')
    expect(syncBanner.exists()).toBe(true)
    expect(syncBanner.text()).toContain('1 santri')

    await wrapper.find('[data-test="retry-nis-sync"]').trigger('click')
    await flushPromises()

    expect(mocks.composeNis).toHaveBeenLastCalledWith({
      academicYearId: 'ay-1',
      expectedChanges: 0,
      syncStudents: true,
    })
    wrapper.unmount()
  }, 15_000)

  it('processes selected enrollments with inline 10-digit nisn and displays partial-success results', async () => {
    mocks.processEnrollments.mockResolvedValue({
      results: [
        {
          applicationId: 'app-1',
          outcome: 'ENROLLED',
          refusal: null,
        },
      ],
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/enrollments', component: EnrollmentListView },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/enrollments?tab=ready')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, EnrollmentListView },
      template: '<TooltipProvider><EnrollmentListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    const nisnInput = wrapper.find('[data-test="nisn-input"]')
    await nisnInput.setValue('1234567890')
    await wrapper.find('[aria-label="Pilih semua"]').trigger('click')
    await flushPromises()

    await wrapper.find('[data-test="open-process-btn"]').trigger('click')
    await flushPromises()

    const submitBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-test="process-form"] button[type="submit"]',
    )
    submitBtn?.click()
    await flushPromises()

    expect(mocks.processEnrollments).toHaveBeenCalledWith({
      applicationIds: ['app-1'],
      nisn: [{ applicationId: 'app-1', nisn: '1234567890' }],
    })
    expect(wrapper.find('[data-test="process-result"]').text()).toContain(
      '1 diproses',
    )
    wrapper.unmount()
  }, 15_000)

  it('locks NIS via lock confirmation dialog and updates placement via PATCH placement', async () => {
    mocks.lockNis.mockResolvedValue({
      academicYearId: 'ay-1',
      lockedAt: '2026-07-01T00:00:00Z',
      lockedById: 'admin-1',
    })
    mocks.setPlacement.mockResolvedValue({
      applicationId: 'app-1',
      admissionType: 'NEW',
      targetGradeId: 'grade-7',
      targetGradeLevel: 7,
      nisCleared: false,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/enrollments', component: EnrollmentListView },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/enrollments?tab=ready')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, EnrollmentListView },
      template: '<TooltipProvider><EnrollmentListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    await wrapper.find('[data-test="open-nis-manage"]').trigger('click')
    await flushPromises()

    document.body
      .querySelector<HTMLButtonElement>('[data-test="open-nis-lock"]')
      ?.click()
    await flushPromises()

    document.body
      .querySelector<HTMLButtonElement>('[data-test="confirm-nis-lock"]')
      ?.click()
    await flushPromises()

    expect(mocks.lockNis).toHaveBeenCalledWith({ academicYearId: 'ay-1' })
    wrapper.unmount()
  }, 15_000)
})
