// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { identityClient } from '@/shared/api/clients'
import { accountsApi } from '../../settings/api/accountsApi'
import { savingsApi } from '../api/savingsApi'
import StudentSavingsDetailView from './StudentSavingsDetailView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const pushMock = vi.hoisted(() => vi.fn())
const routeParams = vi.hoisted(() => ({ userId: 'user-stu-1' }))

vi.mock('vue-router', () => ({
  useRoute: () => ({ params: routeParams }),
  useRouter: () => ({ push: pushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => held.codes.includes(code) }),
}))

vi.mock('@/shared/api/clients', () => ({
  financeClient: { GET: vi.fn(), POST: vi.fn() },
  identityClient: { GET: vi.fn() },
}))

vi.mock('../api/savingsApi', () => ({
  savingsApi: {
    listAccounts: vi.fn(),
    listTransactions: vi.fn(),
    deposit: vi.fn(),
    withdraw: vi.fn(),
    voidTransaction: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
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
  name: 'SelectStub',
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const dateInputStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :disabled="disabled" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const actionCellStub = defineComponent({
  name: 'ActionCellStub',
  props: {
    items: Array,
    viewLabel: String,
    hideEdit: Boolean,
    hideDelete: Boolean,
  },
  template:
    '<div><button v-for="item in items" :key="item.label" type="button" @click="item.onClick()">{{ item.label }}</button></div>',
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
  DatePicker: dateInputStub,
  ActionCell: actionCellStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleTx = {
  id: 'stx-1',
  slipNumber: 'TAB-202612-0001',
  savingsAccountId: 'sav-1',
  transactionDate: '2026-12-04',
  type: 'DEPOSIT' as const,
  cashAccountId: 'ca-1',
  amount: 200000,
  balanceAfter: 500000,
  note: 'Setoran mingguan',
  status: 'POSTED' as const,
  voidReason: null,
  processedById: 'u-1',
  journalEntryId: 'je-1',
  createdAt: '2026-12-04T00:00:00.000Z',
  updatedAt: '2026-12-04T00:00:00.000Z',
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(StudentSavingsDetailView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('StudentSavingsDetailView', () => {
  const originalPrint = window.print

  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
    routeParams.userId = 'user-stu-1'
    held.codes = [
      'finance-savings.read',
      'finance-savings.transact',
      'finance-savings.void',
    ]
    vi.mocked(savingsApi.listTransactions).mockResolvedValue({
      data: [sampleTx],
      meta: {
        total: 1,
        page: 1,
        limit: 10,
        accountId: 'sav-1',
        userId: 'user-stu-1',
        studentId: 'stu-1',
        studentNis: '241001',
        studentName: 'Ahmad Zaki',
        currentBalance: 500000,
        isActive: true,
      },
    })
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue([
      {
        id: 'ca-1',
        code: 'KAS_TUNAI',
        name: 'Kas Tunai Bendahara',
        type: 'CASH',
        coaAccountId: 'coa-1101',
        accountHolder: null,
        accountNumber: null,
        bankName: null,
        balance: 1000000,
        isDefault: true,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
    vi.mocked(identityClient.GET).mockResolvedValue({
      data: {
        data: {
          name: 'MTs Persis 241 Al-Ikhlash',
          address: 'Jl. Raya Garut No. 241',
          nsm: '121232050001',
          npsn: '20277777',
          phone: '0262-123456',
          email: 'info@mts241.sch.id',
        },
      },
      response: new Response(null, { status: 200 }),
    })
  })

  afterEach(() => {
    document.body.className = ''
    window.print = originalPrint
  })

  it('renders student savings summary, prints slip with SchoolUnit letterhead, and voids transaction with voidReason', async () => {
    const printSpy = vi.fn()
    window.print = printSpy
    vi.mocked(savingsApi.voidTransaction).mockResolvedValue({
      ...sampleTx,
      status: 'VOIDED',
      voidReason: 'Salah input setor',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    const summary = wrapper.get('[data-testid="savings-account-summary"]')
    expect(summary.text()).toContain('241001')
    expect(summary.text()).toContain('Ahmad Zaki')
    expect(summary.text()).toContain('500.000')
    expect(wrapper.text()).toContain('TAB-202612-0001')

    const printSlipBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Cetak Slip'))
    expect(printSlipBtn).toBeDefined()
    await printSlipBtn?.trigger('click')
    await flushPromises()

    expect(identityClient.GET).toHaveBeenCalledWith('/school-units/letterhead')
    const slip = wrapper.get('[data-testid="savings-slip-print-sheet"]')
    expect(slip.text()).toContain('MTs Persis 241 Al-Ikhlash')
    expect(slip.text()).toContain('TAB-202612-0001')
    expect(slip.text()).toContain('Ahmad Zaki')
    expect(slip.text()).toContain('200.000')

    await wrapper
      .get('[data-testid="print-savings-slip-button"]')
      .trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)

    const voidBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Batalkan'))
    expect(voidBtn).toBeDefined()
    await voidBtn?.trigger('click')
    await flushPromises()

    const voidDialog = wrapper.get('[data-testid="void-reason-dialog"]')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(savingsApi.voidTransaction).not.toHaveBeenCalled()

    await voidDialog
      .get('textarea[name="voidReason"]')
      .setValue('Salah input setor')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(savingsApi.voidTransaction).toHaveBeenCalledWith('stx-1', {
      voidReason: 'Salah input setor',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'savings'],
    })
    wrapper.unmount()

    held.codes = ['finance-savings.read']
    const readOnly = mountView()
    await flushPromises()

    expect(
      readOnly.wrapper
        .find('[data-testid="savings-slip-button-stx-1"]')
        .exists(),
    ).toBe(true)
    expect(readOnly.wrapper.findComponent(actionCellStub).exists()).toBe(false)
    readOnly.wrapper.unmount()
  })

  it('keeps summary, filter bar, and DataTable mounted during filter refetch', async () => {
    let resolveFiltered!: (value: {
      data: (typeof sampleTx)[]
      meta: {
        total: number
        page: number
        limit: number
        accountId: string
        userId: string
        studentId: string
        studentNis: string
        studentName: string
        currentBalance: number
        isActive: boolean
      }
    }) => void

    const { wrapper } = mountView()
    await flushPromises()

    expect(
      wrapper.find('[data-testid="savings-account-summary"]').exists(),
    ).toBe(true)

    vi.mocked(savingsApi.listTransactions).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveFiltered = resolve
        }),
    )

    await wrapper.get('[data-slot="filter-button"]').trigger('click')
    await wrapper
      .get('[data-testid="filter-savings-type-select"]')
      .setValue('DEPOSIT')
    await flushPromises()

    expect(
      wrapper.find('[data-testid="savings-account-summary"]').exists(),
    ).toBe(true)
    expect(
      wrapper.get('[data-testid="savings-account-summary"]').text(),
    ).toContain('Ahmad Zaki')
    expect(
      wrapper.find('[data-testid="filter-savings-type-select"]').exists(),
    ).toBe(true)

    resolveFiltered({
      data: [sampleTx],
      meta: {
        total: 1,
        page: 1,
        limit: 10,
        accountId: 'sav-1',
        userId: 'user-stu-1',
        studentId: 'stu-1',
        studentNis: '241001',
        studentName: 'Ahmad Zaki',
        currentBalance: 500000,
        isActive: true,
      },
    })
    await flushPromises()

    expect(savingsApi.listTransactions).toHaveBeenLastCalledWith(
      'user-stu-1',
      expect.objectContaining({
        page: 1,
        type: 'DEPOSIT',
      }),
    )
    wrapper.unmount()
  })

  it('says on the slip that the letterhead failed to load', async () => {
    vi.mocked(identityClient.GET).mockRejectedValue(new Error('offline'))
    const { wrapper } = mountView()
    await flushPromises()

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Cetak Slip'))!
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="savings-slip-print-dialog"]')
    expect(dialog.get('[role="alert"]').text()).toContain('Kop slip')
  })
})
