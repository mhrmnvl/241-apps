// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { integrationsApi } from '../api/integrationsApi'
import IntegrationsView from './IntegrationsView.vue'

const held = vi.hoisted(() => ({
  codes: ['finance-integrations.read', 'finance-integrations.post'],
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/integrationsApi', () => ({
  integrationsApi: {
    listAdmissionPayments: vi.fn(),
    postAdmissionPayments: vi.fn(),
    listPayrollRuns: vi.fn(),
    postPayrollRun: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
    listAccounts: vi.fn(),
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
const comboboxStub = defineComponent({
  name: 'AppComboboxStub',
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
const checkboxStub = defineComponent({
  props: { modelValue: Boolean, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="checkbox" :id="id" :checked="modelValue" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.checked)" />',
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
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  FormattedNumberInput: numberInputStub,
  Checkbox: checkboxStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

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
    balance: 5000000,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleFunds = [
  {
    id: 'fund-spp',
    code: 'SPP',
    name: 'SPP & Operasional',
    restriction: 'UNRESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 3000000,
  },
  {
    id: 'fund-bos',
    code: 'BOS',
    name: 'Dana BOS',
    restriction: 'RESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 2,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 2000000,
  },
  {
    id: 'fund-tab',
    code: 'TABUNGAN',
    name: 'Tabungan Santri',
    restriction: 'RESTRICTED' as const,
    kind: 'SAVINGS' as const,
    description: null,
    isSystem: true,
    isActive: true,
    sortOrder: 3,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 1000000,
  },
]

const sampleAccounts = [
  {
    id: 'coa-5101',
    code: '5101',
    name: 'Beban Penggajian & Honorarium',
    type: 'EXPENSE' as const,
    normalBalance: 'DEBIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'coa-4109',
    code: '4109',
    name: 'Pendapatan Lain-lain',
    type: 'REVENUE' as const,
    normalBalance: 'CREDIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleAdmissionPayments = [
  {
    paymentId: 'pay-verified-1',
    applicationId: 'app-1',
    registrationNumber: 'PPDB-2026-001',
    applicantName: 'Aisyah Putri',
    waveName: 'Gelombang 1',
    amount: 200000,
    status: 'VERIFIED' as const,
    transferDate: '2026-12-02T00:00:00.000Z',
    verifiedAt: '2026-12-02T10:00:00.000Z',
    bankAccount: {
      id: 'bank-1',
      bankName: 'BSI',
      accountNumber: '7123456789',
      accountHolder: 'MTs 241',
    },
    importedJournalId: null,
    importedEntryNumber: null,
    statusMismatch: false,
  },
  {
    paymentId: 'pay-mismatch-2',
    applicationId: 'app-2',
    registrationNumber: 'PPDB-2026-002',
    applicantName: 'Budi Santoso',
    waveName: 'Gelombang 1',
    amount: 250000,
    status: 'REJECTED' as const,
    transferDate: '2026-12-01T00:00:00.000Z',
    verifiedAt: null,
    bankAccount: null,
    importedJournalId: 'je-ppdb-2',
    importedEntryNumber: 'KM-202612-0009',
    statusMismatch: true,
  },
  {
    paymentId: 'pay-zero-3',
    applicationId: 'app-3',
    registrationNumber: 'PPDB-2026-003',
    applicantName: 'Candra Wijaya',
    waveName: 'Gelombang Beasiswa',
    amount: 0,
    status: 'VERIFIED' as const,
    transferDate: null,
    verifiedAt: '2026-12-02T10:00:00.000Z',
    bankAccount: null,
    importedJournalId: null,
    importedEntryNumber: null,
    statusMismatch: false,
  },
]

const samplePayrollRuns = [
  {
    id: 'run-orig-superseded',
    year: 2026,
    month: 11,
    kind: 'ORIGINAL' as const,
    sequence: 1,
    status: 'APPROVED' as const,
    note: 'Gaji November',
    approvedAt: '2026-11-28T10:00:00.000Z',
    createdAt: '2026-11-27T10:00:00.000Z',
    totals: {
      employeeCount: 25,
      gross: 20500000,
      deductions: 500000,
      net: 20000000,
    },
    postedNet: 20000000,
    deltaNet: 0,
    superseded: true,
    importedJournalId: 'je-pay-1',
    importedEntryNumber: 'KK-202611-0010',
  },
  {
    id: 'run-adj-positive',
    year: 2026,
    month: 11,
    kind: 'ADJUSTMENT' as const,
    sequence: 1,
    status: 'APPROVED' as const,
    note: 'Tambahan tunjangan',
    approvedAt: '2026-11-30T10:00:00.000Z',
    createdAt: '2026-11-30T09:00:00.000Z',
    totals: {
      employeeCount: 25,
      gross: 21000000,
      deductions: 500000,
      net: 20500000,
    },
    postedNet: 20000000,
    deltaNet: 500000,
    superseded: false,
    importedJournalId: null,
    importedEntryNumber: null,
  },
  {
    id: 'run-noop',
    year: 2026,
    month: 10,
    kind: 'ADJUSTMENT' as const,
    sequence: 1,
    status: 'APPROVED' as const,
    note: 'Rekonsiliasi nol',
    approvedAt: '2026-10-30T10:00:00.000Z',
    createdAt: '2026-10-30T09:00:00.000Z',
    totals: {
      employeeCount: 25,
      gross: 19000000,
      deductions: 500000,
      net: 18500000,
    },
    postedNet: 18500000,
    deltaNet: 0,
    superseded: false,
    importedJournalId: null,
    importedEntryNumber: null,
  },
  {
    id: 'run-negative',
    year: 2026,
    month: 9,
    kind: 'ADJUSTMENT' as const,
    sequence: 1,
    status: 'APPROVED' as const,
    note: 'Koreksi turun gaji',
    approvedAt: '2026-09-30T10:00:00.000Z',
    createdAt: '2026-09-30T09:00:00.000Z',
    totals: {
      employeeCount: 25,
      gross: 18300000,
      deductions: 500000,
      net: 17800000,
    },
    postedNet: 18000000,
    deltaNet: -200000,
    superseded: false,
    importedJournalId: null,
    importedEntryNumber: null,
  },
]

function mountIntegrations() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(IntegrationsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('IntegrationsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = ['finance-integrations.read', 'finance-integrations.post']
    vi.mocked(integrationsApi.listAdmissionPayments).mockResolvedValue(
      sampleAdmissionPayments,
    )
    vi.mocked(integrationsApi.listPayrollRuns).mockResolvedValue(
      samplePayrollRuns,
    )
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
    vi.mocked(accountsApi.listAccounts).mockResolvedValue(sampleAccounts)
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
  })

  it('displays PPDB queue with statusMismatch warning badge, filters unpostable entries, and posts selected VERIFIED payments', async () => {
    vi.mocked(integrationsApi.postAdmissionPayments).mockResolvedValue({
      importedCount: 1,
      totalAmount: 200000,
      entries: [],
    })

    const { wrapper, invalidateSpy } = mountIntegrations()
    await flushPromises()

    expect(wrapper.text()).toContain('PPDB-2026-001')
    expect(wrapper.text()).toContain('Aisyah Putri')
    const mismatchBadge = wrapper.get(
      '[data-testid="admission-mismatch-badge-pay-mismatch-2"]',
    )
    expect(mismatchBadge.text()).toContain('Status Tidak Sinkron')
    expect(wrapper.text()).toContain('KM-202612-0009')

    const zeroCheckbox = wrapper.find(
      '[data-testid="admission-select-pay-zero-3"]',
    )
    if (zeroCheckbox.exists()) {
      expect((zeroCheckbox.element as HTMLInputElement).disabled).toBe(true)
    }
    const mismatchCheckbox = wrapper.find(
      '[data-testid="admission-select-pay-mismatch-2"]',
    )
    if (mismatchCheckbox.exists()) {
      expect((mismatchCheckbox.element as HTMLInputElement).disabled).toBe(true)
    }

    const postBtn = wrapper.get('[data-testid="post-admission-button"]')
    expect((postBtn.element as HTMLButtonElement).disabled).toBe(true)

    await wrapper
      .get('[data-testid="admission-select-pay-verified-1"]')
      .setValue(true)
    await flushPromises()

    expect((postBtn.element as HTMLButtonElement).disabled).toBe(false)
    await postBtn.trigger('click')
    await flushPromises()

    expect(integrationsApi.postAdmissionPayments).toHaveBeenCalledWith(
      expect.objectContaining({
        paymentIds: ['pay-verified-1'],
        cashAccountId: 'ca-1',
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'integrations'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'dashboard'],
    })
    wrapper.unmount()
  })

  it('shows superseded and reconciled badges, enforces multi-fund payroll split SUM === abs(delta), excludes SAVINGS, and handles negative delta recovery', async () => {
    vi.mocked(integrationsApi.postPayrollRun).mockResolvedValue({
      payrollRunId: 'run-adj-positive',
      year: 2026,
      month: 11,
      kind: 'ADJUSTMENT',
      sequence: 1,
      postedNetBefore: 20000000,
      deltaNet: 500000,
      postedNetAfter: 20500000,
      journal: {
        id: 'je-new-1',
        entryNumber: 'KK-202612-0020',
        entryDate: '2026-12-05T00:00:00.000Z',
        description: 'Pembayaran gaji',
        sourceType: 'PAYROLL_IMPORT',
        sourceId: 'run-adj-positive',
        sourceRef: 'PAYROLL_RUN:run-adj-positive',
        status: 'POSTED',
        reversesEntryId: null,
        reversedByEntryId: null,
        createdById: 'u-1',
        createdAt: '2026-12-05T00:00:00.000Z',
        lines: [],
      },
    })

    const { wrapper } = mountIntegrations()
    await flushPromises()

    const payrollTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Antrean Gaji'))
    if (!payrollTab) {
      throw new Error('Payroll tab not found')
    }
    await payrollTab.trigger('mousedown')
    await payrollTab.trigger('click')
    await flushPromises()

    expect(
      wrapper
        .get('[data-testid="payroll-superseded-badge-run-orig-superseded"]')
        .text(),
    ).toContain('Tergantikan')
    expect(
      (
        wrapper.get('[data-testid="open-post-payroll-run-orig-superseded"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)

    expect(
      wrapper.get('[data-testid="payroll-reconciled-badge-run-noop"]').text(),
    ).toContain('Terekonsiliasi')
    expect(
      (
        wrapper.get('[data-testid="open-post-payroll-run-noop"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)

    await wrapper
      .get('[data-testid="open-post-payroll-run-adj-positive"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="payroll-post-dialog"]')
    expect(
      dialog.find('[data-testid="payroll-recovery-account-select"]').exists(),
    ).toBe(false)

    const fund0 = dialog.get('[data-testid="payroll-alloc-fund-0"]')
    expect(fund0.text()).toContain('SPP')
    expect(fund0.text()).toContain('BOS')
    expect(fund0.text()).not.toContain('Tabungan Santri')

    await dialog.get('[data-testid="add-payroll-allocation"]').trigger('click')
    await flushPromises()

    await dialog
      .get('[data-testid="payroll-alloc-fund-0"]')
      .setValue('fund-spp')
    await dialog
      .get('[data-testid="payroll-alloc-amount-0"]')
      .setValue('300000')
    await dialog
      .get('[data-testid="payroll-alloc-fund-1"]')
      .setValue('fund-bos')
    await dialog
      .get('[data-testid="payroll-alloc-amount-1"]')
      .setValue('199999')
    await flushPromises()

    const submitBtn = dialog.get('[data-testid="submit-post-payroll"]')
    expect((submitBtn.element as HTMLButtonElement).disabled).toBe(true)

    await dialog
      .get('[data-testid="payroll-alloc-amount-1"]')
      .setValue('200000')
    await flushPromises()
    expect((submitBtn.element as HTMLButtonElement).disabled).toBe(false)

    await submitBtn.trigger('submit')
    await flushPromises()

    const firstCall = vi.mocked(integrationsApi.postPayrollRun).mock.calls[0]
    if (!firstCall) {
      throw new Error('postPayrollRun was not called')
    }
    const calledPayload = firstCall[0]
    expect(calledPayload).toEqual(
      expect.objectContaining({
        payrollRunId: 'run-adj-positive',
        cashAccountId: 'ca-1',
        allocations: [
          { fundId: 'fund-spp', amount: 300000 },
          { fundId: 'fund-bos', amount: 200000 },
        ],
      }),
    )
    expect('recoveryAccountCode' in calledPayload).toBe(false)

    await wrapper
      .get('[data-testid="open-post-payroll-run-negative"]')
      .trigger('click')
    await flushPromises()

    const negDialog = wrapper.get('[data-testid="payroll-post-dialog"]')
    const recoverySelect = negDialog.get(
      '[data-testid="payroll-recovery-account-select"]',
    )
    await recoverySelect.setValue('4109')
    await negDialog
      .get('[data-testid="payroll-alloc-fund-0"]')
      .setValue('fund-spp')
    await negDialog
      .get('[data-testid="payroll-alloc-amount-0"]')
      .setValue('200000')
    await flushPromises()

    await negDialog.get('[data-testid="submit-post-payroll"]').trigger('submit')
    await flushPromises()

    expect(integrationsApi.postPayrollRun).toHaveBeenLastCalledWith(
      expect.objectContaining({
        payrollRunId: 'run-negative',
        allocations: [{ fundId: 'fund-spp', amount: 200000 }],
        recoveryAccountCode: '4109',
      }),
    )
    wrapper.unmount()
  })
})
