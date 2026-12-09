// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { dashboardService } from '../services/dashboardService'
import { useDashboard } from './useDashboard'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
    hasAnyPermission: (...codes: string[]) =>
      codes.some((code) => held.codes.includes(code)),
  }),
}))

vi.mock('../services/dashboardService', () => ({
  dashboardService: {
    getSummary: vi.fn(),
    getContext: vi.fn(),
    getLogoPreviewBlob: vi.fn(),
  },
}))

const DummyView = defineComponent({ template: '<div />' })

async function mountComposable(initialUrl = '/') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: DummyView }],
  })
  await router.push(initialUrl)
  await router.isReady()

  let state!: ReturnType<typeof useDashboard>
  const Host = defineComponent({
    setup() {
      state = useDashboard()
      return () => null
    },
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [
        router,
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
  await flushPromises()
  return { wrapper, router, state }
}

describe('useDashboard', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = ['correspondence-letters.read', 'correspondence-settings.read']
    vi.mocked(dashboardService.getSummary).mockImplementation((year) =>
      Promise.resolve({
        year: year ?? new Date().getFullYear(),
        outgoingIssuedCount: 12,
        outgoingDraftCount: 3,
        outgoingReservedCount: 2,
        incomingCount: 5,
        pendingDispositionCount: 1,
      }),
    )
    vi.mocked(dashboardService.getContext).mockResolvedValue({
      activeAcademicYearName: '2026/2027',
      degraded: false,
      schoolProfile: {
        name: 'MTs Persis 241 Al-Ikhlash',
        npsn: '20278901',
        nsm: '121232040001',
        address: 'Jl. Madrasah No. 1',
        phone: '022-5550199',
        email: 'surat@mts241.sch.id',
      },
    })
    vi.mocked(dashboardService.getLogoPreviewBlob).mockResolvedValue(null)
  })

  it('loads summary and context, syncs selectedYear with URL query, and refetches when year changes', async () => {
    const { wrapper, router, state } = await mountComposable('/?year=2025')

    expect(state.selectedYear.value).toBe(2025)
    expect(dashboardService.getSummary).toHaveBeenCalledWith(2025)
    expect(dashboardService.getContext).toHaveBeenCalledTimes(1)
    expect(dashboardService.getLogoPreviewBlob).toHaveBeenCalledTimes(1)
    expect(state.summary.value?.outgoingIssuedCount).toBe(12)
    expect(state.context.value?.activeAcademicYearName).toBe('2026/2027')
    expect(state.canReadLetters.value).toBe(true)
    expect(state.canReadSettings.value).toBe(true)
    expect(state.canReadTemplates.value).toBe(false)

    state.setYear(2024)
    await flushPromises()

    expect(router.currentRoute.value.query.year).toBe('2024')
    expect(dashboardService.getSummary).toHaveBeenCalledWith(2024)
    expect(state.summary.value?.year).toBe(2024)
    wrapper.unmount()
  })

  it('falls back to currentYear when URL year is missing or below 2000', async () => {
    const currentYear = new Date().getFullYear()
    const { wrapper, state } = await mountComposable('/?year=1999')

    expect(state.selectedYear.value).toBe(currentYear)
    expect(state.yearOptions.value).toEqual([
      currentYear + 1,
      currentYear,
      currentYear - 1,
      currentYear - 2,
    ])
    expect(dashboardService.getSummary).toHaveBeenCalledWith(currentYear)
    wrapper.unmount()
  })

  it('skips logo preview fetch when caller lacks letter and setting read permissions', async () => {
    held.codes = ['correspondence-incoming.read']
    const { wrapper } = await mountComposable()

    expect(dashboardService.getLogoPreviewBlob).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})
