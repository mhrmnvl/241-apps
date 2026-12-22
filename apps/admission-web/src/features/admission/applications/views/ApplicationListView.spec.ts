// @vitest-environment happy-dom
import type * as PlatformAuth from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import ApplicationListView from './ApplicationListView.vue'

const mocks = vi.hoisted(() => ({
  listApplications: vi.fn(),
  listWaves: vi.fn(),
  getActiveWaves: vi.fn(),
  getGrades: vi.fn(),
  adminRegisterApplicant: vi.fn(),
  permissions: ['admissions.read'] as string[],
}))

vi.mock('../api/applicationAdminApi', () => ({
  listApplications: mocks.listApplications,
}))

vi.mock('../api/assistedRegistrationApi', () => ({
  adminRegisterApplicant: mocks.adminRegisterApplicant,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('../../landing/api/landingPublicApi', () => ({
  getActiveWaves: mocks.getActiveWaves,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getGrades: mocks.getGrades,
}))

vi.mock('@mts241alikhlash/platform/auth', async (importOriginal) => ({
  ...(await importOriginal<typeof PlatformAuth>()),
  useRoleGuard: () => ({
    can: (perm: string) => mocks.permissions.includes(perm),
  }),
}))

describe('ApplicationListView', () => {
  beforeEach(() => {
    mocks.listApplications.mockReset()
    mocks.listWaves.mockReset()
    mocks.getActiveWaves.mockReset()
    mocks.getGrades.mockReset()
    mocks.adminRegisterApplicant.mockReset()
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.getActiveWaves.mockResolvedValue({
      waves: [],
      requiredDocuments: [],
    })
    mocks.getGrades.mockResolvedValue([])
    mocks.listApplications.mockResolvedValue({
      data: [
        {
          id: 'app-1',
          userId: 'u-1',
          waveId: 'w-1',
          registrationNumber: 'PPDB-2026-0001',
          fullName: 'Budi Santoso',
          status: 'SUBMITTED',
          createdAt: '2026-05-01T00:00:00Z',
          updatedAt: '2026-05-01T00:00:00Z',
          _count: { documents: 2 },
          wave: { id: 'w-1', code: 'G1', name: 'Gelombang 1' },
          payment: { status: 'PENDING' },
        },
      ],
      meta: { total: 1, page: 1, limit: 10 },
    })
  })

  it('applies URL query filters and gates Tambah Pendaftar button on admissions.create', async () => {
    mocks.permissions = ['admissions.read']
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/applicants', component: ApplicationListView },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/applicants?status=SUBMITTED&search=Budi')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, ApplicationListView },
      template: '<TooltipProvider><ApplicationListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.listApplications).toHaveBeenCalledWith(
      expect.objectContaining({ status: 'SUBMITTED', search: 'Budi' }),
    )
    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.text()).not.toContain('Tambah Pendaftar')
  }, 15_000)
})
