// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { waveSchema } from '../schemas/waveSchema'
import WaveListView from './WaveListView.vue'

const mocks = vi.hoisted(() => ({
  listWaves: vi.fn(),
  createWave: vi.fn(),
  updateWave: vi.fn(),
  deleteWave: vi.fn(),
  getAcademicYears: vi.fn(),
}))

vi.mock('../api/waveApi', () => ({
  listWaves: mocks.listWaves,
  createWave: mocks.createWave,
  updateWave: mocks.updateWave,
  deleteWave: mocks.deleteWave,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getAcademicYears: mocks.getAcademicYears,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('WaveListView and waveSchema', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
  })

  it('coerces empty registrationFee from FormattedNumberInput to 0 in waveSchema', () => {
    const parsed = waveSchema.safeParse({
      code: 'G1',
      name: 'Gelombang 1',
      academicYearId: 'ay-1',
      startDate: '2026-05-01',
      endDate: '2026-07-01',
      quota: 50,
      registrationFee: '',
      description: '',
      isActive: true,
    })
    expect(parsed.success).toBe(true)
    if (parsed.success) {
      expect(parsed.data.registrationFee).toBe(0)
    }
  })

  it('sends boolean isActive query param, formats integer registrationFee in IDR, and handles empty academic years', async () => {
    mocks.getAcademicYears.mockResolvedValue([])
    mocks.listWaves.mockResolvedValue({
      data: [
        {
          id: 'w-1',
          academicYearId: 'ay-1',
          academicYear: { id: 'ay-1', name: '2026/2027' },
          code: 'G1',
          name: 'Gelombang 1',
          startDate: '2026-05-01T00:00:00Z',
          endDate: '2026-07-01T00:00:00Z',
          quota: 100,
          filledCount: 25,
          registrationFee: 150000,
          isActive: true,
          _count: { applications: 25 },
        },
      ],
      meta: { total: 1, page: 1, limit: 10 },
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/admin/waves', component: WaveListView }],
    })
    await router.push('/admin/waves?isActive=true')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, WaveListView },
      template: '<TooltipProvider><WaveListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.listWaves).toHaveBeenCalledWith(
      expect.objectContaining({ isActive: true }),
    )
    expect(wrapper.text()).toContain('Gelombang 1')
    expect(wrapper.text()).toContain('150.000')

    const dialog = { closeAlert: vi.fn(), setLoading: vi.fn() }
    wrapper.getComponent(ActionCell).vm.$emit('delete', dialog)
    await flushPromises()
    expect(mocks.deleteWave.mock.calls[0]?.[0]).toBe('w-1')
    expect(dialog.closeAlert).toHaveBeenCalledOnce()
  }, 15_000)
})
