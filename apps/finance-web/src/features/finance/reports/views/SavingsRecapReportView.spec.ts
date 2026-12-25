// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { reportsApi } from '../api/reportsApi'
import SavingsRecapReportView from './SavingsRecapReportView.vue'

const held = vi.hoisted(() => ({
  codes: ['finance-reports.read', 'finance-reports.export'],
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/reportsApi', () => ({
  reportsApi: {
    getSavingsRecap: vi.fn(),
    getSavingsCard: vi.fn(),
    exportReport: vi.fn(),
    getLetterhead: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const selectStub = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const datePickerStub = defineComponent({
  props: { modelValue: String, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" data-testid="savings-as-of-date" :id="id" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  DatePicker: datePickerStub,
}

const sampleRecapItems = Array.from({ length: 60 }, (_, idx) => ({
  accountId: `sav-${idx + 1}`,
  userId: `user-${idx + 1}`,
  studentId: `stu-${idx + 1}`,
  studentName: idx === 0 ? 'Ahmad Fauzan' : `Santri Tabungan ${idx + 1}`,
  nis: `241${String(idx + 1).padStart(3, '0')}`,
  gradeName: 'VII-A',
  isActive: true,
  totalDeposits: 400000,
  totalWithdrawals: 75000,
  currentBalance: 325000,
}))

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(SavingsRecapReportView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

describe('SavingsRecapReportView', () => {
  const originalPrint = window.print

  beforeEach(() => {
    vi.clearAllMocks()
    vi.setSystemTime(new Date('2026-12-01T05:00:00.000Z'))
    document.body.className = ''
    held.codes = ['finance-reports.read', 'finance-reports.export']

    vi.mocked(reportsApi.getLetterhead).mockResolvedValue({
      name: 'MTs Persis 241 Al-Ikhlash',
      address: 'Garut',
      npsn: '20277777',
      nsm: '121232050001',
    })

    vi.mocked(reportsApi.getSavingsRecap).mockResolvedValue({
      asOfDate: '2026-12-31',
      totals: {
        accountCount: 11,
        totalDeposits: 4400000,
        totalWithdrawals: 825000,
        totalSavingsLiability: 3575000,
      },
      items: sampleRecapItems,
    })
    vi.mocked(reportsApi.getSavingsCard).mockResolvedValue({
      accountId: 'sav-1',
      userId: 'user-1',
      studentId: 'stu-1',
      studentName: 'Ahmad Fauzan',
      nis: '241001',
      gradeName: 'VII-A',
      isActive: true,
      asOfDate: '2026-12-31',
      totalDeposits: 400000,
      totalWithdrawals: 75000,
      currentBalance: 325000,
      transactions: [
        {
          id: 'stx-1',
          slipNumber: 'TAB-202612-0001',
          savingsAccountId: 'sav-1',
          transactionDate: '2026-12-02T00:00:00.000Z',
          type: 'DEPOSIT',
          cashAccountId: 'ca-1',
          amount: 400000,
          balanceAfter: 400000,
          note: 'Setoran mingguan',
          status: 'POSTED',
          voidReason: null,
          processedById: 'tu-1',
          journalEntryId: 'je-1',
          createdAt: '2026-12-02T00:00:00.000Z',
          updatedAt: '2026-12-02T00:00:00.000Z',
        },
      ],
    })
  })

  afterEach(() => {
    window.print = originalPrint
    vi.useRealTimers()
  })

  it('renders recap totals, filters by asOfDate with page reset, opens student savings card modal, prints, and exports Excel', async () => {
    const printSpy = vi.fn()
    window.print = printSpy
    vi.mocked(reportsApi.exportReport).mockResolvedValue(new Blob(['xlsx']))

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('4.400.000')
    expect(wrapper.text()).toContain('825.000')
    expect(wrapper.text()).toContain('3.575.000')
    expect(wrapper.text()).toContain('Ahmad Fauzan')

    await wrapper
      .get('button[aria-label="Halaman berikutnya"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('2 / 2')

    await wrapper
      .get('[data-testid="savings-as-of-date"]')
      .setValue('2026-12-15')
    await flushPromises()

    expect(wrapper.text()).toContain('1 / 2')
    expect(reportsApi.getSavingsRecap).toHaveBeenLastCalledWith(
      expect.objectContaining({ asOfDate: '2026-12-15' }),
    )

    await wrapper
      .get('[data-testid="savings-card-button-user-1"]')
      .trigger('click')
    await flushPromises()
    expect(reportsApi.getSavingsCard).toHaveBeenCalledWith(
      'user-1',
      expect.objectContaining({ asOfDate: '2026-12-15' }),
    )
    const cardDialog = wrapper.get('[data-testid="savings-card-dialog"]')
    expect(cardDialog.text()).toContain('TAB-202612-0001')
    expect(cardDialog.text()).toContain('325.000')

    await wrapper.get('[data-testid="print-report-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(document.body.classList.contains('printing-report')).toBe(true)

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenCalledWith(
      'savings-recap',
      expect.objectContaining({ asOfDate: '2026-12-15' }),
    )

    wrapper.unmount()

    const unhandled = vi.fn()
    window.addEventListener('unhandledrejection', unhandled)
    vi.mocked(reportsApi.exportReport).mockRejectedValueOnce(new Error('fail'))
    const errWrapper = mountView()
    await flushPromises()
    await errWrapper
      .get('[data-testid="export-report-button"]')
      .trigger('click')
    await flushPromises()
    expect(toast.error).toHaveBeenCalledTimes(1)
    expect(unhandled).not.toHaveBeenCalled()
    window.removeEventListener('unhandledrejection', unhandled)
    errWrapper.unmount()

    held.codes = ['finance-reports.read']
    const readOnly = mountView()
    await flushPromises()
    expect(readOnly.find('[data-testid="export-report-button"]').exists()).toBe(
      false,
    )
    readOnly.unmount()
  })

  it('hides stale summary totals and print table on refetch error, disables actions while fetching, and retries via Muat Ulang', async () => {
    held.codes = ['finance-reports.read', 'finance-reports.export']

    const wrapper = mountView()
    await flushPromises()

    expect(
      wrapper.find('[data-testid="savings-recap-summary-strip"]').exists(),
    ).toBe(true)
    expect(
      wrapper.find('[data-testid="savings-recap-print-table"]').exists(),
    ).toBe(true)

    let rejectRefetch: ((err: Error) => void) | undefined
    const pendingRefetch = new Promise<never>((_resolve, reject) => {
      rejectRefetch = reject
    })
    vi.mocked(reportsApi.getSavingsRecap).mockReturnValueOnce(pendingRefetch)

    await wrapper
      .get('[data-testid="savings-as-of-date"]')
      .setValue('2026-12-20')
    await flushPromises()

    expect(
      (
        wrapper.get('[data-testid="print-report-button"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)
    expect(
      (
        wrapper.get('[data-testid="export-report-button"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)

    rejectRefetch?.(new Error('refetch failed'))
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(
      wrapper.find('[data-testid="savings-recap-summary-strip"]').exists(),
    ).toBe(false)
    expect(
      wrapper.find('[data-testid="savings-recap-print-table"]').exists(),
    ).toBe(false)

    await wrapper
      .get('[data-testid="savings-recap-retry"] button')
      .trigger('click')
    await flushPromises()

    expect(
      wrapper.get('[data-testid="savings-recap-summary-strip"]').text(),
    ).toContain('3.575.000')
    expect(
      wrapper.find('[data-testid="savings-recap-print-table"]').exists(),
    ).toBe(true)
    wrapper.unmount()
  })
})
