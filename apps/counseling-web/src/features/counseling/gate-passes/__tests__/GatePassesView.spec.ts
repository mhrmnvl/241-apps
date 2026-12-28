// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import {
  gatePassFormZod,
  toCreateGatePassInput,
} from '../schemas/gatePassSchema'
import GatePassesView from '../views/GatePassesView.vue'

type GatePassDto = components['schemas']['GatePassDto']

const OUT_GATE_PASS: GatePassDto = {
  id: 'gp-1',
  passNumber: 'IZ-2026-0001',
  studentId: 'stu-1',
  studentUserId: 'usr-s1',
  studentNameSnapshot: 'Ahmad Fauzan',
  studentNisSnapshot: '241001',
  classroomId: 'cls-1',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  passDate: '2026-12-08',
  direction: 'EXIT_RETURN',
  reasonCategory: 'FAMILY',
  reason: 'Menjenguk kakek sakit di rumah sakit',
  departureTime: '09:30:00',
  expectedReturnTime: '13:00:00',
  actualReturnTime: null,
  pickupPersonName: 'Bapak Hasyim',
  pickupPersonRelation: 'Ayah',
  status: 'OUT',
  approvedById: 'usr-1',
  approvedByName: 'Ustadz Ali',
  notes: 'Membawa kartu izin',
  createdAt: '2026-12-08T02:30:00Z',
  updatedAt: '2026-12-08T02:30:00Z',
}

const EARLY_GATE_PASS: GatePassDto = {
  id: 'gp-2',
  passNumber: 'IZ-2026-0002',
  studentId: 'stu-2',
  studentUserId: 'usr-s2',
  studentNameSnapshot: 'Budi Santoso',
  studentNisSnapshot: '241002',
  classroomId: 'cls-1',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  passDate: '2026-12-08',
  direction: 'EXIT_EARLY',
  reasonCategory: 'ILLNESS',
  reason: 'Demam tinggi perlu istirahat di rumah',
  departureTime: '10:15:00',
  expectedReturnTime: null,
  actualReturnTime: null,
  pickupPersonName: 'Ibu Sari',
  pickupPersonRelation: 'Ibu',
  status: 'COMPLETED',
  approvedById: 'usr-1',
  approvedByName: 'Ustadz Ali',
  notes: null,
  createdAt: '2026-12-08T03:15:00Z',
  updatedAt: '2026-12-08T03:15:00Z',
}

function mockGatePassesGet(
  rows: GatePassDto[] = [OUT_GATE_PASS, EARLY_GATE_PASS],
) {
  return vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
    if (path === '/counseling-references/classrooms') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/semesters') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/school-profile') {
      return Promise.resolve({
        data: {
          statusCode: 200,
          message: 'Success',
          data: { name: 'MTs Persis 241 Al-Ikhlash' },
        },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/students') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    return Promise.resolve({
      data: {
        statusCode: 200,
        message: 'Success',
        data: rows,
        meta: { total: rows.length, page: 1, limit: 10 },
      },
      response: new Response(null, { status: 200 }),
    })
  })
}

async function mountGatePasses(permissions: string[], path = '/gate-passes') {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    username: 'piket1',
    isActive: true,
    name: 'Petugas Piket',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/gate-passes', component: GatePassesView },
      { path: '/students/:studentId', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(GatePassesView))
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, router }
}

describe('GatePassesView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('hides write actions and skips reference queries for read-only users while keeping print slip available', async () => {
    const getSpy = mockGatePassesGet()
    const { wrapper } = await mountGatePasses(['counseling-gate-passes.read'])
    await flushPromises()

    expect(wrapper.text()).toContain('IZ-2026-0001')
    expect(wrapper.text()).toContain('IZ-2026-0002')
    expect(wrapper.text()).not.toContain('LATE_ENTRY')
    expect(wrapper.find('[data-testid="add-gate-pass-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="mark-returned-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[aria-label="Opsi"]').exists()).toBe(false)
    expect(
      getSpy.mock.calls.some((call) =>
        String(call[0]).startsWith('/counseling-references/'),
      ),
    ).toBe(false)

    const printButtons = wrapper.findAll(
      'tbody [data-testid="print-gate-pass-slip-button"]',
    )
    expect(printButtons).toHaveLength(2)
    await printButtons[0]?.trigger('click')
    await flushPromises()

    const dialog = document.body.querySelector('[data-gate-pass-slip-dialog]')
    expect(dialog).not.toBeNull()
    expect(dialog?.textContent).toContain('IZ-2026-0001')
    expect(dialog?.textContent).toContain('Ahmad Fauzan')

    wrapper.unmount()
  })

  it('shows Tandai Kembali only on OUT passes for managers and submits RETURNED with Jakarta HH:mm at midnight', async () => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-12-08T17:05:00Z'))

    mockGatePassesGet([OUT_GATE_PASS, EARLY_GATE_PASS])
    const patchSpy = vi.spyOn(counselingClient, 'PATCH').mockResolvedValue({
      data: {
        statusCode: 200,
        message: 'Updated',
        data: {
          ...OUT_GATE_PASS,
          status: 'RETURNED',
          actualReturnTime: '00:05:00',
        },
      },
      response: new Response(null, { status: 200 }),
    })

    const { wrapper } = await mountGatePasses([
      'counseling-gate-passes.read',
      'counseling-gate-passes.manage',
    ])
    await flushPromises()

    const returnButtons = wrapper.findAll(
      'tbody [data-testid="mark-returned-button"]',
    )
    expect(returnButtons).toHaveLength(1)

    await returnButtons[0]?.trigger('click')
    await flushPromises()

    const returnDialog = document.body.querySelector(
      '[data-testid="gate-pass-return-dialog"]',
    )
    expect(returnDialog).not.toBeNull()
    const timePicker = returnDialog?.querySelector('[data-slot="time-picker"]')
    expect(timePicker?.textContent?.replace(/\s+/g, '')).toBe('00:05')

    const form = returnDialog?.querySelector('form')
    form?.dispatchEvent(
      new Event('submit', { bubbles: true, cancelable: true }),
    )
    await flushPromises()

    expect(patchSpy).toHaveBeenCalledWith('/counseling-gate-passes/{id}', {
      params: { path: { id: 'gp-1' } },
      body: {
        status: 'RETURNED',
        actualReturnTime: '00:05',
        notes: 'Membawa kartu izin',
      },
    })

    wrapper.unmount()
  })

  it('offers only EXIT_RETURN and EXIT_EARLY in direction filter and create dialog', async () => {
    mockGatePassesGet([])
    const { wrapper } = await mountGatePasses([
      'counseling-gate-passes.read',
      'counseling-gate-passes.manage',
      'counseling-dashboard.read',
    ])
    await flushPromises()

    await wrapper.get('[data-slot="filter-button"]').trigger('click')
    await flushPromises()
    document.body
      .querySelector('[role="dialog"] [role="combobox"]')
      ?.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }),
      )
    await flushPromises()

    const filterOptionsText = document.body.textContent ?? ''
    expect(filterOptionsText).toContain('Izin Keluar & Kembali')
    expect(filterOptionsText).toContain('Izin Pulang Awal')
    expect(filterOptionsText).not.toContain('Terlambat')
    expect(filterOptionsText).not.toContain('LATE_ENTRY')

    await wrapper.find('[data-testid="add-gate-pass-button"]').trigger('click')
    await flushPromises()

    const formDialog = [
      ...document.body.querySelectorAll('[data-slot="dialog-content"]'),
    ].at(-1)
    expect(formDialog?.textContent).toContain('Izin')
    expect(formDialog?.textContent).not.toContain('LATE_ENTRY')

    wrapper.unmount()
  })

  it('shows retryable error alert when gate passes query fails', async () => {
    vi.spyOn(counselingClient, 'GET').mockRejectedValue(
      new Error('Server error'),
    )
    const { wrapper } = await mountGatePasses(['counseling-gate-passes.read'])
    await flushPromises()

    expect(wrapper.find('[role="alert"]').text()).toContain(
      'Data izin keluar-masuk belum bisa dimuat',
    )
    expect(wrapper.text()).toContain('Coba lagi')

    wrapper.unmount()
  })

  it('preserves notes when editing gate pass from list and hides expectedReturnTime on EXIT_EARLY', async () => {
    mockGatePassesGet([OUT_GATE_PASS, EARLY_GATE_PASS])
    const patchSpy = vi.spyOn(counselingClient, 'PATCH').mockResolvedValue({
      data: { statusCode: 200, message: 'Updated', data: OUT_GATE_PASS },
      response: new Response(null, { status: 200 }),
    })

    const { wrapper } = await mountGatePasses([
      'counseling-gate-passes.read',
      'counseling-gate-passes.manage',
    ])
    await flushPromises()

    await wrapper
      .findAll('tbody button:has(span.sr-only)')[0]
      ?.trigger('keydown', { key: 'Enter' })
    await flushPromises()

    const editMenuItem = Array.from(
      document.body.querySelectorAll('[role="menuitem"]'),
    ).find((el) => el.textContent?.includes('Ubah')) as HTMLElement | undefined
    expect(editMenuItem).toBeDefined()
    editMenuItem?.click()
    await flushPromises()

    const dialogForm = document.body.querySelector(
      '[data-slot="dialog-content"] form',
    )
    expect(dialogForm).not.toBeNull()
    expect(dialogForm?.textContent).toContain('Perkiraan Jam Kembali')

    dialogForm?.dispatchEvent(
      new Event('submit', { bubbles: true, cancelable: true }),
    )
    await flushPromises()

    expect(patchSpy).toHaveBeenCalledTimes(1)
    const calls = Reflect.get(patchSpy.mock, 'calls')
    const firstCall = Array.isArray(calls) ? calls[0] : undefined
    const init = Array.isArray(firstCall) ? firstCall[1] : undefined
    const body =
      init && typeof init === 'object' ? Reflect.get(init, 'body') : undefined
    const notes =
      body && typeof body === 'object' ? Reflect.get(body, 'notes') : undefined
    expect(notes).toBe('Membawa kartu izin')

    await wrapper
      .findAll('tbody button:has(span.sr-only)')[1]
      ?.trigger('keydown', { key: 'Enter' })
    await flushPromises()
    const editEarlyItem = Array.from(
      document.body.querySelectorAll('[role="menuitem"]'),
    ).find((el) => el.textContent?.includes('Ubah')) as HTMLElement | undefined
    editEarlyItem?.click()
    await flushPromises()

    const earlyForm = document.body.querySelector(
      '[data-slot="dialog-content"] form',
    )
    expect(earlyForm?.textContent).not.toContain('Perkiraan Jam Kembali')

    wrapper.unmount()
  })

  it('validates expectedReturnTime only for EXIT_RETURN and ignores invalid hidden expectedReturnTime on EXIT_EARLY', () => {
    const base = {
      studentId: 'stu-1',
      passDate: '2026-12-08',
      reasonCategory: 'FAMILY' as const,
      reason: 'Acara keluarga',
      departureTime: '09:30',
      expectedReturnTime: '25:00',
      pickupPersonName: '',
      pickupPersonRelation: '',
      notes: '',
    }

    const exitEarly = gatePassFormZod.safeParse({
      ...base,
      direction: 'EXIT_EARLY',
    })
    expect(exitEarly.success).toBe(true)
    if (exitEarly.success) {
      expect(
        toCreateGatePassInput(exitEarly.data).expectedReturnTime,
      ).toBeNull()
    }

    const exitReturn = gatePassFormZod.safeParse({
      ...base,
      direction: 'EXIT_RETURN',
    })
    expect(exitReturn.success).toBe(false)
    if (!exitReturn.success) {
      expect(exitReturn.error.issues[0]?.path).toEqual(['expectedReturnTime'])
    }
  })
})
