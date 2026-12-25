// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { journalsApi } from '../api/journalsApi'
import JournalsView from './JournalsView.vue'

const held = vi.hoisted(() => ({
  codes: ['finance-journals.read', 'finance-journals.manage'],
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/journalsApi', () => ({
  journalsApi: {
    list: vi.fn(),
    getById: vi.fn(),
    postManual: vi.fn(),
    reverse: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listAccounts: vi.fn(),
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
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
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-disabled="disabled"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const comboboxStub = defineComponent({
  props: {
    modelValue: String,
    options: Array,
    disabled: Boolean,
    placeholder: String,
    id: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :id="id" :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})
const dateInputStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :disabled="disabled" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const dateRangeStub = defineComponent({
  props: { modelValue: Object },
  emits: ['update:modelValue'],
  template: '<div data-testid="date-range-stub" />',
})
const numberInputStub = defineComponent({
  props: {
    modelValue: [Number, String],
    disabled: Boolean,
    prefix: String,
    thousands: Boolean,
    numeric: Boolean,
  },
  emits: ['update:modelValue'],
  template:
    '<input type="number" :disabled="disabled" :value="modelValue ?? 0" @input="$emit(\'update:modelValue\', Number($event.target.value))" />',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  AlertDialog: dialogStub,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  DateRangePicker: dateRangeStub,
  FormattedNumberInput: numberInputStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleAccounts = [
  {
    id: 'coa-1101',
    code: '1101',
    name: 'Kas Tunai Bendahara',
    type: 'ASSET' as const,
    normalBalance: 'DEBIT' as const,
    restriction: null,
    parentId: null,
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'coa-5101',
    code: '5101',
    name: 'Beban Listrik',
    type: 'EXPENSE' as const,
    normalBalance: 'DEBIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'coa-2101',
    code: '2101',
    name: 'Utang Biaya',
    type: 'LIABILITY' as const,
    normalBalance: 'CREDIT' as const,
    restriction: null,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'coa-5999',
    code: '5999',
    name: 'Beban Lama',
    type: 'EXPENSE' as const,
    normalBalance: 'DEBIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: false,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleCashAccounts = [
  {
    id: 'ca-1',
    code: 'KAS_TUNAI',
    name: 'Kas Tunai Bendahara',
    type: 'CASH' as const,
    bankName: null,
    accountNumber: null,
    accountHolder: null,
    coaAccountId: 'coa-1101',
    isDefault: true,
    isActive: true,
    balance: 1000000,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleFunds = [
  {
    id: 'fund-spp',
    code: 'SPP',
    name: 'Dana SPP',
    restriction: 'UNRESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 1000000,
  },
]

const sampleJournals = [
  {
    id: 'je-manual',
    entryNumber: 'JU-202612-0001',
    entryDate: '2026-12-04T00:00:00.000Z',
    description: 'Penyesuaian beban listrik',
    sourceType: 'MANUAL_ADJUSTMENT' as const,
    sourceId: null,
    sourceRef: null,
    status: 'POSTED' as const,
    reversesEntryId: null,
    reversedByEntryId: null,
    createdById: 'u-1',
    createdAt: '2026-12-04T00:00:00.000Z',
    lines: [
      {
        id: 'jl-1',
        lineOrder: 1,
        accountId: 'coa-5101',
        fundId: 'fund-spp',
        categoryId: null,
        debit: 400000,
        credit: 0,
        memo: null,
      },
      {
        id: 'jl-2',
        lineOrder: 2,
        accountId: 'coa-2101',
        fundId: null,
        categoryId: null,
        debit: 0,
        credit: 400000,
        memo: null,
      },
    ],
  },
  {
    id: 'je-subledger',
    entryNumber: 'KK-202612-0001',
    entryDate: '2026-12-04T00:00:00.000Z',
    description: 'Pengeluaran kas harian',
    sourceType: 'CASH_OUTFLOW' as const,
    sourceId: 'tx-1',
    sourceRef: null,
    status: 'POSTED' as const,
    reversesEntryId: null,
    reversedByEntryId: null,
    createdById: 'u-1',
    createdAt: '2026-12-04T00:00:00.000Z',
    lines: [
      {
        id: 'jl-3',
        lineOrder: 1,
        accountId: 'coa-5101',
        fundId: 'fund-spp',
        categoryId: null,
        debit: 150000,
        credit: 0,
        memo: null,
      },
      {
        id: 'jl-4',
        lineOrder: 2,
        accountId: 'coa-1101',
        fundId: 'fund-spp',
        categoryId: null,
        debit: 0,
        credit: 150000,
        memo: null,
      },
    ],
  },
  {
    id: 'je-historic',
    entryNumber: 'JU-202611-0001',
    entryDate: '2026-11-30T00:00:00.000Z',
    description: 'Jurnal akun nonaktif historis',
    sourceType: 'MANUAL_ADJUSTMENT' as const,
    sourceId: null,
    sourceRef: null,
    status: 'POSTED' as const,
    reversesEntryId: null,
    reversedByEntryId: null,
    createdById: 'u-1',
    createdAt: '2026-11-30T00:00:00.000Z',
    lines: [
      {
        id: 'jl-5',
        lineOrder: 1,
        accountId: 'coa-5999',
        fundId: 'fund-spp',
        categoryId: null,
        debit: 100000,
        credit: 0,
        memo: null,
      },
      {
        id: 'jl-6',
        lineOrder: 2,
        accountId: 'coa-2101',
        fundId: null,
        categoryId: null,
        debit: 0,
        credit: 100000,
        memo: null,
      },
    ],
  },
]

function mountJournals() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(JournalsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('JournalsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = ['finance-journals.read', 'finance-journals.manage']
    vi.mocked(journalsApi.list).mockResolvedValue({
      data: sampleJournals,
      meta: { total: 2, page: 1, limit: 10 },
    })
    vi.mocked(journalsApi.getById).mockImplementation((id) =>
      Promise.resolve(
        sampleJournals.find((entry) => entry.id === id) ?? sampleJournals[0],
      ),
    )
    vi.mocked(accountsApi.listAccounts).mockResolvedValue(sampleAccounts)
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
  })

  it('disables manual journal submit until sum(debit) === sum(credit) > 0 and lines.length >= 2, and enforces fundId on cash COA', async () => {
    vi.mocked(journalsApi.postManual).mockResolvedValue(sampleJournals[0])

    const { wrapper, invalidateSpy } = mountJournals()
    await flushPromises()

    expect(
      wrapper.find('[data-testid="journals-mobile-filter"]').exists(),
    ).toBe(true)

    await wrapper.get('[data-testid="add-journal-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="manual-journal-dialog"]')
    const submitBtn = dialog.get('[data-testid="submit-manual-journal"]')
    expect((submitBtn.element as HTMLButtonElement).disabled).toBe(true)

    const selects = dialog.findAll('select')
    expect(accountsApi.listAccounts).toHaveBeenCalledWith(undefined)
    expect(selects[0].text()).not.toContain('5999 - Beban Lama')
    await dialog.get('input[name="description"]').setValue('Koreksi kas')
    await selects[0].setValue('coa-1101')
    await dialog.get('[data-testid="journal-line-0-debit"]').setValue('200000')
    await selects[2].setValue('coa-2101')
    await dialog.get('[data-testid="journal-line-1-credit"]').setValue('100000')
    await flushPromises()

    expect((submitBtn.element as HTMLButtonElement).disabled).toBe(true)
    expect(
      dialog.get('[data-testid="journal-balance-indicator"]').text(),
    ).toContain('Belum Seimbang')

    await dialog.get('[data-testid="journal-line-1-credit"]').setValue('200000')
    await flushPromises()

    expect((submitBtn.element as HTMLButtonElement).disabled).toBe(false)
    expect(
      dialog.get('[data-testid="journal-balance-indicator"]').text(),
    ).toContain('Seimbang')

    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(journalsApi.postManual).not.toHaveBeenCalled()
    expect(dialog.text()).toContain('Pos wajib dipilih')

    await selects[1].setValue('fund-spp')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(journalsApi.postManual).toHaveBeenCalledWith(
      expect.objectContaining({
        description: 'Koreksi kas',
        lines: expect.arrayContaining([
          expect.objectContaining({
            accountId: 'coa-1101',
            fundId: 'fund-spp',
            debit: 200000,
            credit: 0,
          }),
          expect.objectContaining({
            accountId: 'coa-2101',
            fundId: null,
            debit: 0,
            credit: 200000,
          }),
        ]),
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'journals'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'dashboard'],
    })
    wrapper.unmount()
  })

  it('disables reversal for subledger entries with explanation and reverses manual journals with reason', async () => {
    vi.mocked(journalsApi.reverse).mockResolvedValue({
      ...sampleJournals[0],
      id: 'je-rev',
      entryNumber: 'JU-202612-0002',
      sourceType: 'REVERSAL',
      reversesEntryId: 'je-manual',
    })

    const { wrapper, invalidateSpy } = mountJournals()
    await flushPromises()

    const cells = wrapper.findAllComponents(ActionCell)
    const subledgerCell = cells.find(
      (cell) => cell.attributes('data-journal-id') === 'je-subledger',
    )
    const manualCell = cells.find(
      (cell) => cell.attributes('data-journal-id') === 'je-manual',
    )
    expect(subledgerCell).toBeDefined()
    expect(manualCell).toBeDefined()

    const subledgerReverse = (
      subledgerCell!.props('items') as {
        label: string
        disabled?: boolean
      }[]
    ).find((item) => item.label.includes('Balik'))
    expect(subledgerReverse?.disabled).toBe(true)

    subledgerCell!.vm.$emit('view')
    await flushPromises()
    const detailDialog = wrapper.get('[data-testid="journal-detail-dialog"]')
    expect(detailDialog.text()).toContain('Batalkan')
    expect(
      (
        detailDialog.get('[data-testid="reverse-journal-button"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)

    await detailDialog
      .get('[data-testid="close-journal-detail"]')
      .trigger('click')
    await flushPromises()

    const manualReverse = (
      manualCell!.props('items') as {
        label: string
        disabled?: boolean
        onClick: () => void
      }[]
    ).find((item) => item.label.includes('Balik'))
    expect(manualReverse?.disabled).toBe(false)
    manualReverse!.onClick()
    await flushPromises()

    const reverseDialog = wrapper.get('[data-testid="reverse-journal-dialog"]')
    await reverseDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(journalsApi.reverse).not.toHaveBeenCalled()
    expect(reverseDialog.text()).toContain('wajib diisi')

    await reverseDialog
      .get('textarea[name="reason"]')
      .setValue('Koreksi nominal')
    await reverseDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(journalsApi.reverse).toHaveBeenCalledWith('je-manual', {
      reason: 'Koreksi nominal',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'journals'],
    })

    const historicCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-journal-id') === 'je-historic')
    expect(historicCell).toBeDefined()
    historicCell!.vm.$emit('view')
    await flushPromises()
    const historicDialog = wrapper.get('[data-testid="journal-detail-dialog"]')
    expect(historicDialog.text()).toContain('5999 - Beban Lama')
    expect(historicDialog.text()).not.toContain('coa-5999')
    wrapper.unmount()
  })
})
