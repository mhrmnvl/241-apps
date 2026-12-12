// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import ApplicantDashboardView from './ApplicantDashboardView.vue'

const mocks = vi.hoisted(() => ({
  getMyApplication: vi.fn(),
  getMyNotifications: vi.fn(),
  getApplicantAnnouncements: vi.fn(),
  markAllNotificationsRead: vi.fn(),
  permissions: ['admissions.apply'] as string[],
}))

vi.mock('../api/myApplicationApi', () => ({
  getMyApplication: mocks.getMyApplication,
  getMyNotifications: mocks.getMyNotifications,
  getApplicantAnnouncements: mocks.getApplicantAnnouncements,
  markAllNotificationsRead: mocks.markAllNotificationsRead,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => mocks.permissions.includes(perm),
  }),
}))

function mountDashboard() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/registration', component: ApplicantDashboardView },
      { path: '/registration/form', component: { template: '<div />' } },
      { path: '/admin/applicants', component: { template: '<div />' } },
    ],
  })
  return mount(ApplicantDashboardView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }], router],
    },
  })
}

describe('ApplicantDashboardView', () => {
  beforeEach(() => {
    mocks.getMyApplication.mockReset()
    mocks.getMyNotifications.mockReset()
    mocks.getApplicantAnnouncements.mockReset()
    mocks.markAllNotificationsRead.mockReset()
    mocks.permissions = ['admissions.apply']
  })

  it('renders application status, registration number, notifications, announcements, and marks notifications read', async () => {
    mocks.getMyApplication.mockResolvedValue({
      id: 'app-1',
      userId: 'u-1',
      waveId: 'w-1',
      registrationNumber: 'PPDB-2026-0001',
      fullName: 'Budi Santoso',
      status: 'SUBMITTED',
      createdAt: '2026-05-01T00:00:00Z',
      updatedAt: '2026-05-01T00:00:00Z',
      parents: [],
      achievements: [],
      scholarships: [],
      documents: [],
      documentTypes: [
        {
          id: 'dt-lat',
          code: 'IJAZAH',
          name: 'Ijazah SD',
          isRequired: false,
          requirement: 'LATER',
          lateDueMonths: 3,
          isActive: true,
          sortOrder: 1,
          dueDate: '2026-10-01',
        },
      ],
      waveIsFull: false,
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
    mocks.getMyNotifications.mockResolvedValue({
      data: [
        {
          id: 'n-1',
          applicationId: 'app-1',
          title: 'Formulir Diterima',
          message: 'Menunggu verifikasi panitia.',
          type: 'INFO',
          readAt: null,
          createdAt: '2026-05-02T00:00:00Z',
        },
      ],
      unreadCount: 1,
    })
    mocks.getApplicantAnnouncements.mockResolvedValue([
      {
        id: 'ann-1',
        title: 'Jadwal Tes',
        content: 'Tes seleksi hari Senin.',
        publishedAt: '2026-05-03T00:00:00Z',
        wave: { id: 'w-1', name: 'Gelombang 1' },
      },
    ])
    mocks.markAllNotificationsRead.mockResolvedValue({
      success: true,
      updatedCount: 1,
    })

    const wrapper = mountDashboard()
    await flushPromises()

    expect(wrapper.text()).toContain('PPDB-2026-0001')
    expect(wrapper.text()).toContain('Formulir Diterima')
    expect(wrapper.text()).toContain('Jadwal Tes')
    expect(wrapper.text()).toContain('Ijazah SD')

    const markBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Tandai semua dibaca'))
    expect(markBtn).toBeDefined()
    await markBtn?.trigger('click')
    await flushPromises()
    expect(mocks.markAllNotificationsRead).toHaveBeenCalledTimes(1)
  })
})
